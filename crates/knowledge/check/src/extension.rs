//! How a project's own subject plugs into `check`, per
//! `design@check@extensions-compiled-into-the-binary`, and when `check` calls it, per
//! `design@check@an-extension-plugs-in-through-phased-hooks`.
//!
//! An extension is a set of checks over a subject one project has, such as thaum's rule quotes
//! verified against a pinned corpus. A binary registers its extensions at compile time and
//! hands them to the commands of [`crate::commands`]; `check` calls each one at fixed points of a run.
//! `check` itself knows no extension.
//!
//! **Two levels.** An [`Extension`] is configured once per manifest, and prepares one
//! [`Prepared`] per tree it judges, because `commits` judges several trees in one run and a
//! message is judged against what its own commit's tree holds. One run can configure it more than
//! once: every command configures it over the working tree's manifest, and a command that judges a
//! tree git holds, `commits`, `check --staged`, `generate --staged` and `check --fix`, configures it
//! again over each such tree's own manifest. So keep nothing from one configuration to the next.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

// What an extension's hooks are handed and return, defined in the modules that produce them.
pub use crate::check::Inputs;
pub use crate::git::{Entry, EntryKind};
pub use crate::model::declared::{normalise_list, normalise_one};
use crate::model::extension::Contribution;
pub use crate::model::generated::{label, rel_from};
pub use crate::model::listing::Outside;
// Published so that an extension's findings and generated files spell a path as the checker's do,
// per `goal@project-specific-capabilities`.
pub use crate::model::slashed;
pub use crate::model::table::DumpRow;
use crate::model::Manifest;
use crate::model::ModelFinding;
use crate::model::{Document, Model};
use crate::Finding;

/// What a tree is prepared for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// `check`: every check of the extension. Over [`Tree::Checkout`] that is the working
    /// tree. Over [`Tree::Snapshot`] it is `check --staged`, the tree git's index would commit,
    /// and it asks for every check the snapshot can answer: one whose subject is filesystem
    /// state has none there, and is listed as not run.
    Check,
    /// One commit's tree under `commits`, over [`Tree::Snapshot`]. A check whose subject is filesystem state has no
    /// subject here, per `design@check@extension-leaves-out-checks-not-about-the-tree`, and a release the
    /// tree cannot supply is a finding of the tree rather than a could-not-run.
    Commit,
    /// `index`: what the extension generates, and nothing fetched over the network. Over
    /// [`Tree::Snapshot`] it is `generate --staged`, or `check --fix` computing what the tree git's
    /// index would commit needs; an extension that refuses a snapshot there makes `--fix` refuse
    /// a partial commit rather than compare nothing.
    Index,
}

/// The tree being judged.
///
/// Exhaustive, so a new kind of tree makes every extension say how it reads it, per
/// `design@knowledge-architect@ne-minimal`. The tree git's index would commit is not a new kind,
/// per `design@check@an-extension-reads-a-snapshot`: it is a
/// [`Snapshot`], read from git objects like a commit's, and [`Snapshot::revision`] says which.
#[derive(Clone, Copy)]
pub enum Tree<'a> {
    /// The working tree. An extension may read the filesystem under this root: a subject such
    /// as a vendored corpus is filesystem state, per `design@check@model-then-checks`.
    Checkout(&'a Path),
    /// A tree read from git objects only: one commit's, under `commits`, or the one git's index
    /// would commit, under `check --staged`, `generate --staged` and the comparison `check --fix`
    /// makes before it writes. Nothing under the working directory is its content.
    Snapshot(&'a Snapshot),
}

/// Which tree a [`Snapshot`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision<'a> {
    /// The tree of the commit this names.
    Commit(&'a str),
    /// The tree `git commit` would record now: HEAD's, with the index's changes.
    Index,
}

/// A tree read from git objects, as an extension may read it.
pub struct Snapshot {
    root: PathBuf,
    /// The commit read, or `None` for the tree git's index would commit.
    sha: Option<String>,
    listing: Vec<PathBuf>,
    /// Every blob already read for the walk, so an extension asking for one costs nothing.
    blobs: BTreeMap<PathBuf, String>,
}

impl Snapshot {
    pub(crate) fn new(
        root: &Path,
        source: crate::git::Source,
        listing: Vec<PathBuf>,
        blobs: BTreeMap<PathBuf, String>,
    ) -> Self {
        Snapshot {
            root: root.to_path_buf(),
            sha: match source {
                crate::git::Source::Commit(sha) => Some(sha.to_string()),
                crate::git::Source::Index => None,
            },
            listing,
            blobs,
        }
    }

    /// Which tree this is.
    pub fn revision(&self) -> Revision<'_> {
        match &self.sha {
            Some(sha) => Revision::Commit(sha),
            None => Revision::Index,
        }
    }

    fn source(&self) -> crate::git::Source<'_> {
        match &self.sha {
            Some(sha) => crate::git::Source::Commit(sha),
            None => crate::git::Source::Index,
        }
    }

    /// Whether the tree holds a path, as a file, a symlink or a gitlink.
    pub fn holds(&self, rel: &Path) -> bool {
        self.listing.iter().any(|p| p == rel)
    }

    /// The text of each path the tree holds as a file, read in one batch. A path the tree does
    /// not hold, or whose bytes are not text, is absent from the answer.
    ///
    /// # Errors
    ///
    /// Returns the I/O error of the one `git cat-file --batch` that reads the paths not yet
    /// held in memory: git could not be spawned, or it failed, its reason in the error.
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

    /// The name of the blob at a path, which stays the same across snapshots that hold the same
    /// bytes. An extension keys what it parsed from a blob by it, so a parse is paid once per
    /// content rather than once per commit.
    ///
    /// `None` for a path the snapshot does not hold, though git names a blob for some: the empty
    /// blob for an entry staged as intent-to-add, which a commit does not record.
    pub fn object_id(&self, rel: &Path) -> Option<String> {
        if !self.holds(rel) {
            return None;
        }
        crate::git::rev_parse(&self.root, &crate::git::object_name(self.source(), rel))
    }
}

/// A file an extension generates, and the text it must hold now.
pub struct Generated {
    /// Where the file is generated, relative to the project's root.
    pub rel: PathBuf,
    /// The text the file must hold now. `check` takes a file that differs from it by line endings
    /// alone as current, and a command that writes the file writes it as it is here.
    pub text: String,
    /// What a reader has to know or do beyond running `generate` when the committed file differs. The
    /// `generated` check prints that command first, so do not repeat it here.
    pub action: &'static str,
}

/// What an extension's checks produced over one tree.
///
/// Non-exhaustive: an extension starts from `ExtensionReport::default()` and writes the fields
/// it fills, so a new field is not a breaking change for it.
// Non-exhaustive per `design@knowledge-architect@ne-minimal`.
#[derive(Default)]
#[non_exhaustive]
pub struct ExtensionReport {
    /// Every finding the extension's checks raised over the tree, merged after `check`'s.
    pub findings: Vec<Finding>,
    /// The names of the checks that got no input and did not run, printed as not run rather
    /// than counted, because a count nobody took reads as nothing found.
    pub not_run: Vec<&'static str>,
    /// The extension's block of the summary, printed after `check`'s count lines. Each line
    /// starts with a newline, as `check`'s lines do.
    pub summary: String,
}

/// What an extension made of its tables.
///
/// Non-exhaustive, for the reason [`ExtensionReport`] is.
// Non-exhaustive per `design@knowledge-architect@ne-minimal`.
#[derive(Default)]
#[non_exhaustive]
pub struct Resolution {
    /// Declarations it refused, each a finding of phase 1. A refused declaration is absent
    /// from its configuration, as `check`'s are.
    pub complaints: Vec<ModelFinding>,
    /// The paths it declares, by the label a finding names them with. Phase 2 asserts that
    /// each exists, with `check`'s own declared paths.
    pub paths: Vec<(String, Vec<PathBuf>)>,
    /// The files it generates. The walk leaves them out, and the `generated` check reads them
    /// as committed.
    pub generated: Vec<PathBuf>,
}

/// Configure every extension against a manifest, and record in the manifest what each made of
/// its tables.
///
/// **A table no registered extension claims, and a claimed table the manifest does not hold,
/// are phase-1 findings**, per `design@model@an-extension-claims-its-manifest-tables`. The
/// first is a declaration nothing reads, which a session would take for a regime in force; the
/// second would let a manifest switch an extension off by leaving its table out.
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
        // Each extension's complaints are one family, in the place of its registration.
        let mut theirs = resolution.complaints;
        crate::model::sort_by_source(&mut theirs, ModelFinding::source);
        contribution.complaints.extend(theirs);
        contribution.paths.extend(resolution.paths);
        contribution.generated.extend(resolution.generated);
    }
    crate::model::extension::contribute(manifest, contribution);
}

/// An extension, configured once per manifest.
pub trait Extension {
    /// The top-level manifest tables it reads.
    fn tables(&self) -> &'static [&'static str];

    /// Read its tables out of the manifest. Called once per manifest, before the walk, by
    /// [`configure`]; a table it claims that the manifest does not hold is already reported.
    fn resolve(&mut self, manifest: &Manifest) -> Resolution;

    /// The names of its checks, as the `checked:` line prints them after `check`'s.
    fn checks(&self) -> &'static [&'static str];

    /// Its observation rows for `model`, merged into `check`'s. Runs without the foundation,
    /// as `model` does.
    fn dump(&self, model: &Model) -> Vec<crate::model::table::DumpRow>;

    /// Read what its checks need for one tree. Runs only once `check`'s first three phases
    /// passed over that tree, so a run that stops earlier resolves and fetches nothing.
    ///
    /// # Errors
    ///
    /// An implementation returns a could-not-run message, naming the cause, when it cannot read
    /// what its checks need over `tree`. The caller judges nothing more of that tree: a command
    /// over the working tree or the index stops with the message, and `commits` reports that
    /// commit's tree as not loading.
    fn prepare(
        &mut self,
        manifest: &Manifest,
        model: &Model,
        tree: Tree<'_>,
        purpose: Purpose,
    ) -> Result<Box<dyn Prepared>, String>;
}

/// An extension prepared for one tree.
pub trait Prepared {
    /// Every check of the extension over the tree, in the last phase.
    fn check(&self, model: &Model, manifest: &Manifest, inputs: &Inputs) -> ExtensionReport;

    /// The rules a commit message is judged by, against this tree.
    fn check_message(&self, message: &Document) -> Vec<Finding>;

    /// The files the extension generates, with the text they must hold for this tree.
    fn generated(&self, model: &Model, manifest: &Manifest) -> Vec<Generated>;
}

#[cfg(test)]
mod tests {
    use super::{configure, Extension, Prepared, Purpose, Resolution, Tree};
    use crate::model::Manifest;
    use crate::model::ManifestFinding;
    use crate::model::Model;
    use std::path::Path;

    /// An extension that claims one table and reads nothing out of it.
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

    /// An extension that refuses one declaration and declares one path.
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

    /// The claim: what `resolve` returns reaches the phases: a refusal stops phase 1, and a
    /// declared path is asserted in phase 2.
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
                local_document_committed: false,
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

    /// The kind of a complaint of the manifest's resolution.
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
        // A key that is not a table is named as what it is. It stands before the first table,
        // or TOML reads it as a key of that table.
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
