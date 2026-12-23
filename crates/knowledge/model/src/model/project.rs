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
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = {name:?}\ncomponents = {components:?}\n\
             [agents]\nharness = []\n[walk]\nskip-dirs = []\nskip-files = []\n{declarations}"
        )).unwrap();
        let anchors = Anchors::of(&manifest, &[] as &[PathBuf]);
        Self {
            manifest,
            anchors,
            docs: BTreeMap::new(),
        }
    }

    /// Compose declarations before observing any of them, including conflicts.
    pub(super) fn with(mut self, parts: &[fn(&mut Project)]) -> Self {
        for part in parts {
            part(&mut self);
        }
        self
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
        let text = if kind == "design" {
            self.docs.insert(
                home.readme,
                format!("# Design\n\n- `design-area@{anchor}@general`\n"),
            );
            let text = self
                .docs
                .entry(home.dir.join("general.md"))
                .or_insert_with(|| "# General\n".into());
            text.push_str(&format!("\n## Entry `subject:{id}`\n### Details\n{body}\n"));
            text
        } else {
            let level = register.level.expect("a heading register");
            let text = self
                .docs
                .entry(home.file)
                .or_insert_with(|| format!("# {kind}\n"));
            text.push_str(&format!(
                "\n{} Entry `##{id}`\n\n{body}\n",
                "#".repeat(usize::from(level))
            ));
            text
        };
        for &(k, a, i) in references {
            text.push_str(&format!("See `{}`.\n", spelled(k, a, i)));
        }
    }

    pub(super) fn into_sources(self) -> (Manifest, Vec<(PathBuf, String)>) {
        (self.manifest, self.docs.into_iter().collect())
    }

    fn observe(mut self) -> (Model, Anchors, Entities) {
        for anchor in self.anchors.all().iter().filter(|a| a.is_component) {
            self.docs
                .entry(anchor.path.join("docs/design/README.md"))
                .or_insert_with(|| "# Design".into());
        }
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

/// Each site reported as a duplicate. The design hierarchy also reports the later definition
/// of a pair as a problem of its own. No other finding may accompany them.
fn duplicate_sites(entities: &Entities) -> Vec<(&Path, u32)> {
    use crate::entity::EntityFinding;
    use crate::finding::ModelFinding;
    let (mut duplicates, mut structure) = (Vec::new(), Vec::new());
    for finding in entities.definition_findings() {
        let source = finding.source().unwrap();
        let site = (source.path().unwrap(), source.line().unwrap());
        match finding {
            ModelFinding::Entities(found) => match &found.kind {
                EntityFinding::Duplicate { .. } => duplicates.push(site),
                EntityFinding::SubjectStructure { .. } => structure.push(site),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
    assert!(
        structure.iter().all(|site| duplicates.contains(site)),
        "{structure:?} beside {duplicates:?}"
    );
    duplicates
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
    let general = Path::new("left/docs/design/general.md");
    assert_eq!(duplicate_sites(&entities), [(general, 3), (general, 7)]);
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
    use crate::records::edges;

    let mut project = Project::new(Path::new("/nowhere"), "a-project", &["left"], "");
    project.entry(
        ("design", "left", "a-decision"),
        "Uses `design@left@a-premise`.\n\n**Examples:**\n\n- `design@left@an-example`\n\n\
         - `relies-on` `design@left@a-premise`",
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
    let items = &entities
        .subjects("left", "design")
        .unwrap()
        .dependencies
        .items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].target.2, "a-premise");
}

/// Repeating a list item in prose adds a site, but leaves the dependency unchanged.
#[test]
fn repeating_a_premise_adds_only_a_citation_site() {
    use crate::records::{edges, Inbound};

    let target = |p: &mut Project| p.entry(("design", "parser", "syntax-rule"), "Grammar.", &[]);
    for (argument, lines) in [
        ("Grammar matters.", vec![7]),
        ("See `design@parser@syntax-rule`.", vec![5, 7]),
    ] {
        let source = |p: &mut Project| {
            p.entry(
                ("design", "compiler", "compile-rule"),
                &format!("{argument}\n\n- `relies-on` `design@parser@syntax-rule`"),
                &[],
            )
        };
        for forward in [true, false] {
            let mut project =
                Project::new(Path::new("/nowhere"), "sample", &["parser", "compiler"], "");
            if forward {
                source(&mut project);
                target(&mut project);
            } else {
                target(&mut project);
                source(&mut project);
            }
            let (model, anchors, entities) = project.observe();
            assert!(entities.definition_findings().is_empty());
            let kind = Kind::new("design");
            let from = (
                kind.clone(),
                "compiler".to_owned(),
                "compile-rule".to_owned(),
            );
            let to = (kind.clone(), "parser".to_owned(), "syntax-rule".to_owned());
            let sites = Inbound::build(&model, &anchors).of(&kind, "parser", "syntax-rule");
            assert_eq!(sites.iter().map(|s| s.line).collect::<Vec<_>>(), lines);
            let items = &entities
                .subjects("compiler", "design")
                .unwrap()
                .dependencies
                .items;
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].target, to);
            assert_eq!(items[0].source, from);
            assert_eq!(&items[0].site, sites.last().unwrap());
            assert_eq!(
                edges(&model, &anchors, &entities, &[kind]),
                [(from, to)].into()
            );
        }
    }
}

/// Contributors write to one layout. Their order can move a definition within a
/// document but cannot change its identity. Duplicates remain visible at both sites.
#[test]
fn compose_design_contributions_before_reading() {
    use crate::entity::Site;
    use crate::records::edges;
    const SYNTAX: Name = ("design", "parser", "syntax-rule");
    const PARSE: Name = ("design", "parser", "stage-design");
    const FORMAT: Name = ("design", "parser", "format-rule");
    const COMPILE: Name = ("design", "compiler", "stage-design");
    fn parser(p: &mut Project) {
        p.entry(SYNTAX, "Syntax.", &[]);
        p.entry(PARSE, "Parser.", &[SYNTAX]);
    }
    fn formatting(p: &mut Project) {
        p.entry(FORMAT, "Formatting.", &[]);
    }
    fn competing(p: &mut Project) {
        p.entry(PARSE, "Alternative.", &[]);
    }
    fn compiler(p: &mut Project) {
        p.entry(COMPILE, "Compiler.", &[PARSE]);
    }

    fn check(parts: &[fn(&mut Project)], declarations: &[(Name, u32)], links: &[(Name, Name)]) {
        let key = |(kind, anchor, id): Name| (Kind::new(kind), anchor.to_owned(), id.to_owned());
        let design = Kind::new("design");
        let project =
            Project::new(Path::new("/nowhere"), "sample", &["parser", "compiler"], "").with(parts);
        let (model, anchors, entities) = project.observe();
        let mut expected = BTreeMap::<_, Vec<Site>>::new();
        for &(name, line) in declarations {
            expected.entry(key(name)).or_default().push(Site {
                file: Path::new(name.1).join("docs/design/general.md"),
                line,
            });
        }
        let actual: BTreeMap<_, _> = entities
            .of_kind(&design)
            .into_iter()
            .map(|(a, id, sites)| (key(("design", a, id)), sites.to_vec()))
            .collect();
        assert_eq!(actual, expected);
        let conflicts = expected
            .values()
            .filter(|sites| sites.len() > 1)
            .flatten()
            .map(|site| (site.file.as_path(), site.line))
            .collect::<Vec<_>>();
        assert_eq!(duplicate_sites(&entities), conflicts);
        if conflicts.is_empty() {
            assert_eq!(
                edges(&model, &anchors, &entities, std::slice::from_ref(&design)),
                links
                    .iter()
                    .map(|&(from, to)| (key(from), key(to)))
                    .collect()
            );
        }
    }
    check(&[parser], &[(SYNTAX, 3), (PARSE, 7)], &[(PARSE, SYNTAX)]);
    check(&[formatting], &[(FORMAT, 3)], &[]);
    check(
        &[parser, formatting],
        &[(SYNTAX, 3), (PARSE, 7), (FORMAT, 12)],
        &[(PARSE, SYNTAX)],
    );
    check(
        &[formatting, parser],
        &[(FORMAT, 3), (SYNTAX, 7), (PARSE, 11)],
        &[(PARSE, SYNTAX)],
    );
    check(&[competing], &[(PARSE, 3)], &[]);
    check(
        &[parser, competing],
        &[(SYNTAX, 3), (PARSE, 7), (PARSE, 12)],
        &[],
    );
    check(&[compiler], &[(COMPILE, 3)], &[]);
    check(
        &[compiler, parser],
        &[(COMPILE, 3), (SYNTAX, 3), (PARSE, 7)],
        &[(COMPILE, PARSE), (PARSE, SYNTAX)],
    );
    check(
        &[parser, compiler],
        &[(COMPILE, 3), (SYNTAX, 3), (PARSE, 7)],
        &[(COMPILE, PARSE), (PARSE, SYNTAX)],
    );
}
