use super::*;
use crate::model::{
    EntityFinding, Misplacement, ModelFinding, RenderContext, TreeFinding, WalkList, MANIFEST_NAME,
};
use std::collections::HashMap;
use std::path::PathBuf;

// Every fixture is written as the bytes it means: the checker reads no string literal of
// its own source, per `design@check@checker-source-literals-are-data`.

/// A manifest declaring `components`, against a root nothing reads.
fn declaring(components: &str) -> Manifest {
    declaring_full(components, "", "[]", "[]", "[]", "[]")
}

/// The same, with every path list the manifest can declare spelled out.
fn declaring_full(
    components: &str,
    extra: &str,
    skip_dirs: &str,
    skip_files: &str,
    exclude: &str,
    ext_files: &str,
) -> Manifest {
    let text = format!(
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"a-project\"\ncomponents = [{components}]\n\n\
             {extra}\n\
             [walk]\nskip-dirs = {skip_dirs}\nskip-files = {skip_files}\n\
             exclude = {exclude}\n\n\
             [ext]\nfiles = {ext_files}\n"
        );
    Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
}

/// The findings against a listing of what exists.
fn findings<S: AsRef<str>>(manifest: &Manifest, present: &[S]) -> Vec<String> {
    findings_over(manifest, present, Model::from_documents(Vec::new()), &[])
}

/// The same, with documents in the model and register options beside the instances.
///
/// The kinds are implied by the listing's shape: a path with an entry beneath it is a
/// directory, which is how every committable tree looks.
fn findings_over<S: AsRef<str>>(
    manifest: &Manifest,
    present: &[S],
    model: Model,
    configs: &[(&str, &str)],
) -> Vec<String> {
    rendered(&found_over(manifest, present, model, configs))
}

/// Each finding as its location, its statement and its repair, rendered for the working tree.
fn rendered(found: &[Finding]) -> Vec<String> {
    // A family converted to variants renders its text from its bricks, as every finding does.
    found
        .iter()
        .map(|f| {
            let (what, action) = f.texts(&RenderContext::default());
            format!("{}  {what}  → {action}", f.location())
        })
        .collect()
}

/// The findings of phase 2 and of everything after it over a listing, each as its location
/// and its kind; a finding of another family fails the test.
fn tree_findings<S: AsRef<str>>(manifest: &Manifest, present: &[S]) -> Vec<(String, TreeFinding)> {
    found_over(manifest, present, Model::from_documents(Vec::new()), &[])
        .iter()
        .map(|f| match f {
            Finding::Model(ModelFinding::Tree(tree)) => (f.location(), tree.kind.clone()),
            other => panic!("a finding of another family: {other:?}"),
        })
        .collect()
}

/// The findings of this family over a listing, its documents and its options, each as its
/// location and its kind; a finding of another family fails the test.
fn kinds_over<S: AsRef<str>>(
    manifest: &Manifest,
    present: &[S],
    model: Model,
    configs: &[(&str, &str)],
) -> Vec<(String, RegistersFinding)> {
    let found = found_over(manifest, present, model, configs);
    let kinds = registers_of(&found);
    assert_eq!(
        kinds.len(),
        found.len(),
        "a finding of another family: {found:#?}"
    );
    kinds
}

/// The findings of this family among `found`, each as its location and its kind.
fn registers_of(found: &[Finding]) -> Vec<(String, RegistersFinding)> {
    found
        .iter()
        .filter_map(|f| match f {
            Finding::Registers(found) => Some((f.location(), found.kind.clone())),
            _ => None,
        })
        .collect()
}

/// The statement and the repair of a kind, as a run over the working tree prints them.
fn texts(kind: &RegistersFinding) -> (String, String) {
    kind.texts(&RenderContext::default())
}

/// The model with an empty design map at each listed path that has none, since every component
/// owes one and a test of another home leaves it out.
fn with_design_maps<S: AsRef<str>>(model: &Model, present: &[S]) -> Model {
    let mut docs: Vec<(PathBuf, String)> = model
        .documents()
        .iter()
        .map(|d| (d.rel.clone(), d.text.to_string()))
        .collect();
    for path in present.iter().map(|p| Path::new(p.as_ref())) {
        if path.ends_with("docs/design/README.md") && docs.iter().all(|(rel, _)| rel != path) {
            docs.push((path.to_path_buf(), "# Design\n".to_string()));
        }
    }
    Model::from_documents(docs)
}

/// The findings themselves, for a test of a family whose findings are variants.
fn found_over<S: AsRef<str>>(
    manifest: &Manifest,
    present: &[S],
    model: Model,
    configs: &[(&str, &str)],
) -> Vec<Finding> {
    let model = with_design_maps(&model, present);
    let committed = HashMap::new();
    let present: HashSet<PathBuf> = present.iter().map(|p| PathBuf::from(p.as_ref())).collect();
    let directories = crate::check::testing::implied_directories(&present);
    let outside = Vec::new();
    let configs: HashMap<PathBuf, String> = configs
        .iter()
        .map(|(p, t)| (PathBuf::from(p), t.to_string()))
        .collect();
    let inputs = Inputs {
        committed: &committed,
        configs: &configs,
        configs_not_text: &std::collections::HashSet::new(),
        generated_unreadable: &std::collections::HashSet::new(),
        present: &present,
        directories: &directories,
        outside: &outside,
        ignored: &HashSet::new(),
        tracked_and_ignored: &[],
        refused: &[],
        links: &[],
        worktrees_ignored: true,
        local_document_ignored: None,
        local_document_committed: false,
        compare_entry: true,
    };
    // What the first phase that finds anything reports, then the shapes: a test here asserts
    // the shapes' own findings, and `model` holds the tests of the phases before them.
    let mut found: Vec<Finding> = match crate::check::foundation(&model, manifest, &inputs) {
        Ok(()) => Vec::new(),
        Err(stop) => stop.findings.into_iter().map(Finding::from).collect(),
    };
    found.extend(check(&model, manifest, &inputs).0);
    found
}

/// Every path a component owes, under `dir`, with its design map and the file-shaped heading homes, the root's
/// goals home among them, which a Component other than the root does not owe.
fn all_of(dir: &str) -> Vec<String> {
    let at = |name: &str| {
        if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        }
    };
    let mut out: Vec<String> = crate::model::declared::COMPONENT_DOCUMENTS
        .iter()
        .map(|n| at(n))
        .collect();
    out.push(at("docs"));
    for name in [
        "design",
        "design/README.md",
        "goals.md",
        "tripwires.md",
        "rejected.md",
    ] {
        out.push(at(&format!("docs/{name}")));
    }
    // An introduction is optional, and kept here as a project would keep an authored one; the
    // retired index is in no tree a current project carries.
    out.push(at("docs/open-issues"));
    out.push(at("docs/open-issues/README.md"));
    if dir.is_empty() {
        out.extend(
            crate::check::testing::PLANS_TREE
                .iter()
                .filter(|p| !p.ends_with("/index.md"))
                .map(|p| p.to_string()),
        );
    }
    // The corpus the declaration below names, which is a declared path like any other.
    for name in ["r", "r/t", "r/v", "r/p", "r/m"] {
        out.push(name.to_string());
    }
    out
}

#[test]
fn a_misplaced_definition_is_reported_by_the_phase_the_helper_reads() {
    // The entity table's finding, phase 3, which the helper here reads beside this check's.
    let manifest = declaring("");
    let model = Model::from_documents(vec![(
        PathBuf::from("docs/goals.md"),
        "# A title `##at-level-one`\n".to_string(),
    )]);
    let found = found_over(&manifest, &all_of(""), model, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        matches!(
            &found[0],
            Finding::Model(ModelFinding::Entities(f)) if matches!(
                &f.kind,
                EntityFinding::MisplacedSlug { id, at: Misplacement::Level(1), .. }
                    if id == "at-level-one"
            )
        ),
        "{found:#?}"
    );
}

// The tests are cut by the part of the check they judge into child modules, each read whole in
// one pass, per `design@methodology@module-split-guidelines`; a child keeps every item's reach,
// so the fixtures above serve every one of them.
mod declarations;
mod entries;
mod homes;
mod plans;
