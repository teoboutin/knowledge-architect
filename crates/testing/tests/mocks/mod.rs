//! Copies of the mock projects under `path@testing@tests/projects/`, each with its handbook.
//!
//! A mock declares the handbook and holds its sources. The pages are absent, since every edit of
//! a method would change them in each mock, so a copy publishes them and the sources alone do not
//! pass `check`.

// Each test file that includes this module uses what it needs of it.
#![allow(dead_code)]

use knowledge_architect_methodology::handbook::{assemble, bundled, Harness, Orientation, Sources};
use knowledge_architect_model::handbook::{DEFINITIONS, OUTPUT, SOURCE};
use knowledge_architect_model::{goal_titles, slashed, Manifest, Model};
use std::path::{Path, PathBuf};

/// One mock project as it sits in this crate, the source of every copy.
pub fn source(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/projects")
        .join(name)
}

/// Copy the project at `from` into `to` and publish its handbook there.
pub fn copy_tree(from: &Path, to: &Path) {
    copy_files(from, to);
    publish(to);
}

fn copy_files(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the copy's directory");
    for entry in std::fs::read_dir(from).expect("a readable mock") {
        let entry = entry.expect("a directory entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_files(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a copied file");
        }
    }
}

/// Write the pages of the handbook the project at `root` declares, and remove the pages of an
/// earlier declaration. A manifest the tool refuses, or one with no handbook, leaves the files as
/// they are, for the test that wrote it.
pub fn publish(root: &Path) {
    let Ok(manifest) = Manifest::load(root) else {
        return;
    };
    if !manifest.handbook() || !manifest.complaints().is_empty() {
        return;
    }
    let mut sources = Sources::new();
    collect(&root.join(SOURCE), Path::new(""), &mut sources);
    let edition = assemble(
        &bundled(),
        &sources,
        manifest.command(),
        manifest.base(),
        &Orientation {
            map: &manifest.project_map(),
            // Some mocks have broken goals on purpose. Their run stops before the handbook.
            goals: &goal_titles(&manifest, &goals(root)).unwrap_or_default(),
            discovery_rows: &manifest.discovery_rows(),
        },
        &Harness::selected(&manifest.harnesses()),
    )
    .expect("the mock's handbook");
    for dir in [OUTPUT].into_iter().chain(DEFINITIONS) {
        if root.join(dir).exists() {
            std::fs::remove_dir_all(root.join(dir)).expect("the earlier pages removed");
        }
    }
    for (rel, text) in edition {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("a page's directory");
        std::fs::write(path, text).expect("a written page");
    }
}

/// The goals of the project alone, which no repository has to hold yet.
fn goals(root: &Path) -> Model {
    let docs = Path::new("docs");
    let mut documents = Vec::new();
    if let Ok(text) = std::fs::read_to_string(root.join("docs/goals.md")) {
        documents.push((docs.join("goals.md"), text));
    }
    if root.join("docs/goals").is_dir() {
        let mut files = Sources::new();
        collect(&root.join("docs/goals"), Path::new(""), &mut files);
        documents.extend(
            files
                .into_iter()
                .map(|(rel, text)| (docs.join("goals").join(rel), text)),
        );
    }
    Model::from_documents(documents)
}

fn collect(dir: &Path, rel: &Path, sources: &mut Sources) {
    for entry in std::fs::read_dir(dir).expect("the handbook's sources") {
        let entry = entry.expect("a directory entry");
        let rel = rel.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            collect(&entry.path(), &rel, sources);
        } else {
            let text = std::fs::read_to_string(entry.path()).expect("a readable source");
            sources.insert(slashed(&rel), text);
        }
    }
}
