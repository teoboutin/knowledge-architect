//! Runs the mock and the test that the documentation of this crate shows to the author of an
//! extension.
//!
//! The example there is only compiled. If a phase came to need one more file, a mock of those four
//! files would no longer reach the extension, and only a run shows that. The files and the steps
//! are repeated here by hand, so change both.

use std::path::Path;

use knowledge_architect::extension::{
    configure, DumpRow, Extension, ExtensionReport, Generated, Inputs, Prepared, Purpose,
    Resolution, Tree,
};
use knowledge_architect::{cli, Custom, Document, Finding, Manifest, Model};
use knowledge_architect_testing::{foundation, run_with};

/// Reports each file named todo.md.
struct Todo;

impl Extension for Todo {
    fn tables(&self) -> &'static [&'static str] {
        &[]
    }

    fn resolve(&mut self, _: &Manifest) -> Resolution {
        Resolution::default()
    }

    fn checks(&self) -> &'static [&'static str] {
        &["todo"]
    }

    fn dump(&self, _: &Model) -> Vec<DumpRow> {
        Vec::new()
    }

    fn prepare(
        &mut self,
        _: &Manifest,
        _: &Model,
        _: Tree<'_>,
        _: Purpose,
    ) -> Result<Box<dyn Prepared>, String> {
        Ok(Box::new(Todo))
    }
}

impl Prepared for Todo {
    fn check(&self, model: &Model, _: &Manifest, _: &Inputs) -> ExtensionReport {
        let mut report = ExtensionReport::default();
        for document in model.documents() {
            if document.rel.ends_with("todo.md") {
                let custom = Custom::at("todo", "left-over", &document.rel, 1, "a todo", "do it");
                report.findings.push(Finding::from(custom));
            }
        }
        report
    }

    fn check_message(&self, _: &Document) -> Vec<Finding> {
        Vec::new()
    }

    fn generated(&self, _: &Model, _: &Manifest) -> Vec<Generated> {
        Vec::new()
    }
}

#[test]
fn the_documented_mock_reaches_the_extension() {
    let scratch = tempfile::TempDir::with_prefix("klarch-extension-author-").expect("a directory");
    let repository = std::process::Command::new("git")
        .args(["init", "-q"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(scratch.path())
        .status()
        .expect("git runs");
    assert!(repository.success());
    let root = scratch.path().join("tests/projects/a-mock");
    for (path, text) in [
        (
            "knowledge-architect.toml",
            "[project]\nname = \"a-mock\"\nchecker-version = \"fixture\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n",
        ),
        ("README.md", "# A mock\n"),
        ("docs/goals.md", "# Goals\n"),
        ("docs/design/README.md", "# Design\n\nNo subject yet.\n"),
        // What the extension reports.
        ("todo.md", "# Something left over\n"),
    ] {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
        std::fs::write(path, text).expect("a file of the mock");
    }

    let mut manifest = Manifest::load(&root).expect("the manifest");
    let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Todo)];
    configure(&mut manifest, &mut extensions);
    let model = Model::build(&manifest, &[]).expect("a model");
    let gathered = cli::Gathered::over(&manifest, &model).expect("what a run reads");
    let inputs = gathered.inputs();
    let stopped = foundation(&model, &manifest, &inputs);
    assert!(stopped.is_ok(), "{:#?}", stopped.err());
    let prepared = extensions[0]
        .prepare(
            &manifest,
            &model,
            Tree::Checkout(manifest.root()),
            Purpose::Check,
        )
        .expect("the extension prepares");
    let report = run_with(
        &model,
        &manifest,
        &inputs,
        &[(extensions[0].checks(), prepared.as_ref())],
    );
    let own: Vec<_> = report.findings.iter().filter_map(Finding::custom).collect();
    let found: Vec<_> = own
        .iter()
        .map(|c| (c.check, c.name, c.source.as_ref().and_then(|s| s.path())))
        .collect();
    assert_eq!(found, [("todo", "left-over", Some(Path::new("todo.md")))]);
}
