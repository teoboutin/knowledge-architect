//! How a project adds checks of its own subject to `check`.
//!
//! An extension is Rust code that a project compiles into its own binary, per
//! `design@check@extensions-compiled-into-the-binary`. The binary hands its extensions to the
//! commands of [`crate::commands`], which call them at fixed points of a run, per
//! `design@check@an-extension-plugs-in-through-phased-hooks`.
//!
//! An [`Extension`] is configured for a manifest and prepares one [`Prepared`] for each tree that
//! is judged. Keep nothing from one configuration to the next. A run that reads a tree from Git,
//! such as `commits` or `check --staged`, configures the extension again for the manifest of each
//! such tree.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub use crate::check::Inputs;
use crate::git::ObjectId;
pub use crate::git::{Entry, EntryKind};
pub use crate::model::declared::{normalise_list, normalise_one};
use crate::model::extension::Contribution;
pub use crate::model::generated::{label, rel_from};
pub use crate::model::listing::Outside;
// An extension should print a path as the checker does.
pub use crate::model::slashed;
pub use crate::model::table::DumpRow;
use crate::model::Manifest;
use crate::model::ModelFinding;
use crate::model::{Document, Model};
use crate::Finding;

/// What a tree is prepared for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// For `check`. Run every check that the tree can answer. Over a [`Tree::Snapshot`], for `check
    /// --staged`, a check of files on disk cannot be answered. Name it in
    /// [`ExtensionReport::not_run`].
    Check,
    /// For one commit of `commits`. Leave out a check whose answer comes from this machine and not
    /// from the commit, per `design@check@extension-leaves-out-checks-not-about-the-tree`. If the
    /// commit lacks something a check needs, report a finding. After an `Err` for the newest
    /// commit no message is judged, and after one for an earlier commit its message is judged
    /// against the newest.
    Commit,
    /// To generate files, for `generate`, `check --fix` and the commands of `history` that write
    /// commits again. Use no network. The tree can be the checkout, the staged tree or a commit.
    /// Refusing a snapshot can make `check --fix` refuse too when changes are staged.
    Index,
}

/// The tree being judged.
///
/// An extension that matches on this without a wildcard stops compiling when a new kind of tree
/// appears, and its author has to decide how to read it. That is wanted, per
/// `design@knowledge-architect@few-public-types-are-non-exhaustive`. The staged tree is no kind of its own.
/// [`Snapshot::revision`] tells it from a commit.
#[derive(Clone, Copy)]
pub enum Tree<'a> {
    /// The files on disk, below this root. An extension may also read files there that the checker
    /// does not, such as a downloaded text.
    Checkout(&'a Path),
    /// A commit or the staged tree. Read it through the methods of [`Snapshot`] alone. The files on
    /// disk can differ from it, and Git asked directly can answer about another index, per
    /// `design@check@an-extension-reads-a-snapshot`.
    Snapshot(&'a Snapshot),
}

/// Which tree a [`Snapshot`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision<'a> {
    /// The tree of this commit.
    Commit(&'a str),
    /// The tree that `git commit` would record now.
    Index,
}

/// A tree read from Git, for an extension to read.
pub struct Snapshot {
    root: PathBuf,
    /// `None` for the staged tree.
    sha: Option<ObjectId>,
    /// Every path of the tree with the id of its content, as Git listed them.
    oids: BTreeMap<PathBuf, String>,
    /// What the walk has read already, so that asking for it again costs nothing.
    blobs: BTreeMap<PathBuf, String>,
}

impl Snapshot {
    pub(crate) fn new(
        root: &Path,
        source: crate::git::Source,
        oids: BTreeMap<PathBuf, String>,
        blobs: BTreeMap<PathBuf, String>,
    ) -> Self {
        Snapshot {
            root: root.to_path_buf(),
            sha: match source {
                crate::git::Source::Commit(sha) => Some(sha.clone()),
                crate::git::Source::Index => None,
            },
            oids,
            blobs,
        }
    }

    /// Which tree this is.
    pub fn revision(&self) -> Revision<'_> {
        match &self.sha {
            Some(sha) => Revision::Commit(sha.as_str()),
            None => Revision::Index,
        }
    }

    fn source(&self) -> crate::git::Source<'_> {
        match &self.sha {
            Some(sha) => crate::git::Source::Commit(sha),
            None => crate::git::Source::Index,
        }
    }

    /// Whether the tree holds this path, as a file, a link or a submodule.
    pub fn holds(&self, rel: &Path) -> bool {
        self.oids.contains_key(rel)
    }

    /// The text of each of these files. One that is missing or is not UTF-8 is left out. Ask
    /// [`Snapshot::holds`] if the difference matters. For a symbolic link, you get the path it
    /// points to and not the text of that file.
    ///
    /// Ask for all the files you need in one call, which starts Git at most once.
    ///
    /// # Errors
    ///
    /// Git could not be started, or it failed. The error holds its reason.
    pub fn read(&self, rels: &[PathBuf]) -> io::Result<BTreeMap<PathBuf, String>> {
        let mut out = BTreeMap::new();
        let mut wanted = Vec::new();
        for rel in rels {
            match self.blobs.get(rel) {
                Some(text) => {
                    out.insert(rel.clone(), text.clone());
                }
                None if self.holds(rel) => wanted.push(rel.clone()),
                None => {}
            }
        }
        if !wanted.is_empty() {
            out.extend(crate::git::blobs(&self.root, self.source(), &wanted)?);
        }
        Ok(out)
    }

    /// The id of the file's content. It is the same in every commit that holds the same bytes, so
    /// an extension can parse a large file once and keep the result under this id.
    ///
    /// `None` for a path that the tree does not hold. This includes a file announced with `git add
    /// -N`, for which Git itself would name an empty one.
    pub fn object_id(&self, rel: &Path) -> Option<String> {
        self.oids.get(rel).cloned()
    }
}

/// A file that an extension generates.
pub struct Generated {
    /// The path from the project's root. Return it in [`Resolution::generated`] too. Otherwise the
    /// check always reports the file as missing.
    pub rel: PathBuf,
    /// The text it must hold. The check ignores a difference in line endings. A command that writes
    /// the file writes exactly this.
    pub text: String,
    /// What else the reader should know or do when the file is out of date. The finding already
    /// names the command to run.
    pub action: &'static str,
}

/// What the checks of an extension found in one tree. Start from `ExtensionReport::default()`, so
/// that a field added later does not break the build.
// Non-exhaustive per `design@knowledge-architect@few-public-types-are-non-exhaustive`.
#[derive(Default)]
#[non_exhaustive]
pub struct ExtensionReport {
    /// What the checks found.
    pub findings: Vec<Finding>,
    /// The checks that could not run on this tree. Name every one. A check that is left out in
    /// silence is listed as performed, and the run can pass.
    pub not_run: Vec<&'static str>,
    /// Lines for the summary, printed after those of the checker. Start each with a newline.
    pub summary: String,
}

/// What an extension read from its tables. Start from `Resolution::default()`, so that a field
/// added later does not break the build.
// Non-exhaustive per `design@knowledge-architect@few-public-types-are-non-exhaustive`.
#[derive(Default)]
#[non_exhaustive]
pub struct Resolution {
    /// The declarations it refused. Each stops the run in phase 1.
    pub complaints: Vec<ModelFinding>,
    /// Paths that must exist, each list with the name that a finding gives it. Phase 2 checks them.
    pub paths: Vec<(String, Vec<PathBuf>)>,
    /// The files it generates. They are not read as documents.
    pub generated: Vec<PathBuf>,
}

/// Let every extension read its tables, and record the results in the manifest.
///
/// A table that no extension claims is a finding of phase 1, and so is a claimed table that is
/// missing. See `design@model@an-extension-claims-its-manifest-tables`.
pub fn configure(manifest: &mut Manifest, extensions: &mut [Box<dyn Extension>]) {
    let mut contribution = Contribution {
        tables: extensions
            .iter()
            .flat_map(|e| e.tables().iter().copied())
            .collect(),
        ..Contribution::default()
    };
    for extension in extensions.iter_mut() {
        let resolution = extension.resolve(manifest);
        let mut theirs = resolution.complaints;
        crate::model::sort_by_source(&mut theirs, ModelFinding::source);
        contribution.complaints.extend(theirs);
        contribution.paths.extend(resolution.paths);
        contribution.generated.extend(resolution.generated);
    }
    crate::model::extension::contribute(manifest, contribution);
}

/// The checks of a project's own subject. The commands call these methods in the order of
/// `design@check@an-extension-plugs-in-through-phased-hooks`.
pub trait Extension {
    /// The names of the top-level tables it reads from the manifest.
    fn tables(&self) -> &'static [&'static str];

    /// Read those tables. A table can be missing here. [`configure`] reports that, so do not report
    /// it again.
    fn resolve(&mut self, manifest: &Manifest) -> Resolution;

    /// The names of its checks, for the `checked:` line.
    fn checks(&self) -> &'static [&'static str];

    /// What to add to the output of `model`. This can run over a project that does not pass.
    fn dump(&self, model: &Model) -> Vec<crate::model::table::DumpRow>;

    /// Read what the checks need for one tree. Called only once phases 1 to 3 have passed, so a
    /// slow read or a download is not wasted on a broken project.
    ///
    /// # Errors
    ///
    /// Return why the tree cannot be examined. The command then stops. `commits` reports that the
    /// newest commit does not load, or judges an earlier message against the newest commit.
    ///
    /// Return an error too if something [`Prepared::check_message`] needs cannot be read, such as a
    /// file that is not UTF-8. For an earlier commit nothing calls [`Prepared::check`], so a finding
    /// raised there would be lost and the message would pass unexamined.
    fn prepare(
        &mut self,
        manifest: &Manifest,
        model: &Model,
        tree: Tree<'_>,
        purpose: Purpose,
    ) -> Result<Box<dyn Prepared>, String>;
}

/// An extension that is ready to judge one tree.
pub trait Prepared {
    /// Run every check over the tree.
    fn check(&self, model: &Model, manifest: &Manifest, inputs: &Inputs) -> ExtensionReport;

    /// Judge a commit message against the tree of its commit, or the newest tree if that one cannot
    /// be read. Only `commits` calls this.
    fn check_message(&self, message: &Document) -> Vec<Finding>;

    /// The files it generates for this tree, both to write them and to compare them.
    fn generated(&self, model: &Model, manifest: &Manifest) -> Vec<Generated>;
}

#[cfg(test)]
mod tests {
    use super::{configure, Extension, Prepared, Purpose, Resolution, Tree};
    use crate::model::Manifest;
    use crate::model::ManifestFinding;
    use crate::model::Model;
    use std::path::Path;

    struct Claiming;

    impl Extension for Claiming {
        fn tables(&self) -> &'static [&'static str] {
            &["claimed"]
        }
        fn resolve(&mut self, _: &Manifest) -> Resolution {
            Resolution::default()
        }
        fn checks(&self) -> &'static [&'static str] {
            &[]
        }
        fn dump(&self, _: &Model) -> Vec<crate::model::table::DumpRow> {
            Vec::new()
        }
        fn prepare(
            &mut self,
            _: &Manifest,
            _: &Model,
            _: Tree<'_>,
            _: Purpose,
        ) -> Result<Box<dyn Prepared>, String> {
            Err("not prepared in this test".to_string())
        }
    }

    struct Resolving {
        complains: bool,
    }

    impl Extension for Resolving {
        fn tables(&self) -> &'static [&'static str] {
            &[]
        }
        fn resolve(&mut self, _: &Manifest) -> Resolution {
            let mut resolution = Resolution::default();
            if self.complains {
                resolution.complaints.push(
                    crate::model::Custom::in_file(
                        "resolving",
                        "resolve",
                        crate::model::MANIFEST_NAME,
                        "theirs",
                        "repair",
                    )
                    .into(),
                );
            } else {
                resolution
                    .paths
                    .push(("a label".to_string(), vec!["no/such".into()]));
            }
            resolution
        }
        fn checks(&self) -> &'static [&'static str] {
            &[]
        }
        fn dump(&self, _: &Model) -> Vec<crate::model::table::DumpRow> {
            Vec::new()
        }
        fn prepare(
            &mut self,
            _: &Manifest,
            _: &Model,
            _: Tree<'_>,
            _: Purpose,
        ) -> Result<Box<dyn Prepared>, String> {
            Err("not prepared in this test".to_string())
        }
    }

    /// What an extension refuses or declares has to stop the run, in the phase where the reader
    /// expects it.
    #[test]
    fn what_an_extension_resolves_reaches_the_phases() {
        use crate::check::{foundation, Inputs};
        use crate::model::foundation::Phase;
        use std::collections::{HashMap, HashSet};
        let stop = |complains: bool| {
            let mut manifest = manifest_with("");
            let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Resolving { complains })];
            configure(&mut manifest, &mut extensions);
            let inputs = Inputs {
                committed: &HashMap::new(),
                configs: &HashMap::new(),
                configs_not_text: &std::collections::HashSet::new(),
                generated_unreadable: &std::collections::HashSet::new(),
                present: &HashSet::new(),
                directories: &HashSet::new(),
                outside: &[],
                ignored: &HashSet::new(),
                tracked_and_ignored: &[],
                refused: &[],
                links: &[],
                worktrees_ignored: true,
                local_document_ignored: None,
                compare_entry: true,
            };
            foundation(&Model::from_documents(Vec::new()), &manifest, &inputs)
                .expect_err("the run stops")
        };
        let refused = stop(true);
        assert_eq!(refused.phase, Phase::Resolution);
        assert_eq!(
            refused.findings[0].custom().expect("a custom").what,
            "theirs"
        );
        let declared = stop(false);
        assert_eq!(declared.phase, Phase::Tree);
        let asserted = crate::model::ModelFinding::from(crate::model::Found::in_file(
            crate::model::TreeFinding::DeclaredPathMissing {
                list: "a label".to_string(),
                path: "no/such".into(),
            },
            crate::model::MANIFEST_NAME,
        ));
        assert!(
            declared.findings.contains(&asserted),
            "{:#?}",
            declared.findings
        );
    }

    fn manifest_with(tables: &str) -> Manifest {
        let text = format!(
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
             skip-files = []\n\n{tables}"
        );
        Manifest::parse(Path::new("/nowhere"), &text).expect("a declaration")
    }

    fn kind(f: &crate::model::ModelFinding) -> ManifestFinding {
        match f {
            crate::model::ModelFinding::Manifest(found) => found.kind.clone(),
            other => panic!("not a finding of the manifest's resolution: {other:?}"),
        }
    }

    fn complaints(tables: &str, extensions: &mut [Box<dyn Extension>]) -> Vec<ManifestFinding> {
        let mut manifest = manifest_with(tables);
        configure(&mut manifest, extensions);
        manifest.complaints().iter().map(kind).collect()
    }

    #[test]
    fn a_table_no_extension_claims_is_a_complaint() {
        // A `[lint]` table left behind, read by nothing, would look like a check in force.
        let found = complaints("[lint]\nexempt-files = []\n", &mut []);
        assert_eq!(
            found,
            [ManifestFinding::UnreadExtensionKey {
                key: "lint".to_string(),
                table: true
            }]
        );
        let found = complaints("[claimed]\n", &mut [Box::new(Claiming)]);
        assert!(found.is_empty(), "a claimed table is read: {found:?}");
        // The key has to come first. After a table, TOML would read it as part of that table.
        let mut manifest = Manifest::parse(
            Path::new("/nowhere"),
            "stray = 1\n[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\n\
             skip-files = []\n",
        )
        .expect("a declaration");
        configure(&mut manifest, &mut []);
        let found: Vec<ManifestFinding> = manifest.complaints().iter().map(kind).collect();
        assert_eq!(
            found,
            [ManifestFinding::UnreadExtensionKey {
                key: "stray".to_string(),
                table: false
            }]
        );
    }

    #[test]
    fn a_claimed_table_the_manifest_leaves_out_is_a_complaint() {
        // Otherwise a manifest could switch an extension off by leaving its table out.
        let found = complaints("", &mut [Box::new(Claiming)]);
        assert_eq!(
            found,
            [ManifestFinding::MissingExtensionTable {
                key: "claimed".to_string()
            }]
        );
    }
}
