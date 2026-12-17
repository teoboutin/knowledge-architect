//! Small heading registers assembled as source observations. The same sources can go
//! through the walk or the snapshot reader. Neither path accepts a hand-built index.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Manifest, Model};
use crate::entity::{spelled, Anchors, Entities, Kind};
use crate::records::{edges_with_missing, records};

type Name<'a> = (&'a str, &'a str, &'a str);

pub(super) struct Project {
    manifest: Manifest,
    anchors: Anchors,
    docs: BTreeMap<PathBuf, String>,
}

impl Project {
    pub(super) fn new(root: &Path, name: &str, components: &[&str], declarations: &str) -> Self {
        let manifest = Manifest::parse(root, &format!(
            "[project]\nchecker-version = \"fixture\"\nname = {name:?}\ncomponents = {components:?}\n\
             [agents]\nharness = []\n[walk]\nskip-dirs = []\nskip-files = []\n{declarations}"
        )).unwrap();
        let anchors = Anchors::of(&manifest, &[] as &[PathBuf]);
        Self {
            manifest,
            anchors,
            docs: BTreeMap::new(),
        }
    }

    pub(super) fn source(&mut self, path: PathBuf, text: &str) {
        assert!(self.docs.insert(path, text.to_owned()).is_none());
    }

    pub(super) fn entry(
        &mut self,
        (kind, anchor, id): Name<'_>,
        body: &str,
        references: &[Name<'_>],
    ) {
        assert!(crate::entity::is_entry_id(id), "invalid heading id {id}");
        let carrier = self.anchors.by_name(anchor).unwrap();
        let register = self.anchors.registers().by_name(kind).unwrap();
        let home = self.anchors.home(carrier, &Kind::new(kind)).unwrap();
        let level = register.level.expect("a heading register");
        let text = self
            .docs
            .entry(home.file)
            .or_insert_with(|| format!("# {kind}\n"));
        text.push_str(&format!(
            "\n{} Entry `##{id}`\n\n{body}\n",
            "#".repeat(usize::from(level))
        ));
        for &(k, a, i) in references {
            text.push_str(&format!("See `{}`.\n", spelled(k, a, i)));
        }
    }

    pub(super) fn into_sources(self) -> (Manifest, Vec<(PathBuf, String)>) {
        (self.manifest, self.docs.into_iter().collect())
    }

    fn observe(self) -> (Model, Anchors, Entities) {
        let (manifest, docs) = self.into_sources();
        let model = Model::from_documents(docs);
        let anchors = Anchors::of(&manifest, model.documents().iter().map(|d| &d.rel));
        let entities = Entities::build(&model, &anchors);
        (model, anchors, entities)
    }
}

/// A missing reference in a declared register retains its own line beside a valid
/// forward edge.
/// Mutation caught in `edges_with_missing` of `path@model@src/records.rs` by replacing
/// `if !entities.defines(&cited.0, a, i)` with `if false`.
#[test]
fn missing_target_beside_forward_edge() {
    let mut project = Project::new(
        Path::new("/nowhere"),
        "a-project",
        &["left"],
        "[locations.notes]\npath = \"notes\"\nregisters = [\"rule\"]\n\
         [registers.rule]\nscope = \"opt-in\"\nshape = \"heading\"\ndir = \"rules\"\nlevel = 2\n",
    );
    project.entry(
        ("rule", "notes", "first-rule"),
        "Both",
        &[
            ("design", "left", "missing-head"),
            ("design", "left", "present-head"),
        ],
    );
    project.entry(("design", "left", "present-head"), "Here", &[]);
    let (model, anchors, entities) = project.observe();
    assert!(entities.definition_findings().is_empty());
    let rule = Kind::new("rule");
    let design = Kind::new("design");
    let start = (rule.clone(), "notes".to_owned(), "first-rule".to_owned());
    let mut missing = Vec::new();
    let links = edges_with_missing(
        &model,
        &anchors,
        &entities,
        &[rule, design.clone()],
        |from, target, site| missing.push((from.clone(), target, site)),
    );
    assert_eq!(missing.len(), 1);
    let (from, target, site) = &missing[0];
    assert_eq!(from, &start);
    assert_eq!(
        target,
        &(design.clone(), "left".to_owned(), "missing-head".to_owned())
    );
    assert_eq!(site.file, Path::new("notes/rules.md"));
    assert_eq!(site.line, 6);
    assert_eq!(
        links,
        [(start, (design, "left".into(), "present-head".into()))].into()
    );
}

/// Two declarations survive collection. The listing uses the first body and the
/// checker can point to both sites.
/// Mutation caught in `report_duplicates` of `path@model@src/entity.rs` by adding
/// `.take(1)` to the live sites.
#[test]
fn duplicate_keeps_both_sites() {
    let mut project = Project::new(Path::new("/nowhere"), "a-project", &["left"], "");
    for body in ["First", "Second"] {
        project.entry(("design", "left", "same-name"), body, &[]);
    }
    let (model, anchors, entities) = project.observe();
    let lines: Vec<_> = entities
        .definition_findings()
        .iter()
        .map(|finding| {
            let source = finding.source().unwrap();
            assert_eq!(source.path(), Some(Path::new("left/docs/design.md")));
            source.line().unwrap()
        })
        .collect();
    assert_eq!(lines, [3, 7]);
    let rows = records(&model, &anchors, &entities, &Kind::new("design"));
    assert_eq!(rows.len(), 1);
    assert!(rows[0].body.contains("First"));
    assert!(!rows[0].body.contains("Second"));
}

/// Both citations are searchable. Only the marked premise is an explicit reliance.
/// Mutation caught in `lists_in` of `path@model@src/records.rs` by accepting
/// `**Examples:**` alongside the requested label.
#[test]
fn an_example_is_not_a_premise() {
    use crate::records::{edges, labelled_lists, RELIES_ON_LABEL};

    let mut project = Project::new(Path::new("/nowhere"), "a-project", &["left"], "");
    project.entry(
        ("design", "left", "a-decision"),
        "Uses `design@left@a-premise`.\n\n**Examples:**\n\n- `design@left@an-example`\n\n\
         **Relies on:**\n\n- `design@left@a-premise`",
        &[],
    );
    project.entry(("design", "left", "an-example"), "Example", &[]);
    project.entry(("design", "left", "a-premise"), "Premise", &[]);
    let (model, anchors, entities) = project.observe();
    assert!(entities.definition_findings().is_empty());
    let design = Kind::new("design");
    let links = edges(&model, &anchors, &entities, std::slice::from_ref(&design));
    let targets: Vec<_> = links.iter().map(|(_, (_, _, id))| id.as_str()).collect();
    assert_eq!(targets, ["a-premise", "an-example"]);
    let rows = records(&model, &anchors, &entities, &design);
    let decision = rows.iter().find(|r| r.id == "a-decision").unwrap();
    let lists = labelled_lists(&model, &decision.site, RELIES_ON_LABEL);
    let premises: Vec<_> = lists
        .iter()
        .flat_map(|list| &list.items)
        .map(|item| item.backticked())
        .collect();
    assert_eq!(premises, [Some("design@left@a-premise")]);
}
