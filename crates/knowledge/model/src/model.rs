//! The model: every live document, read once, scanned once.

use std::collections::HashSet;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::finding::slashed;
use crate::manifest::Manifest;
use crate::scan::{self, Located, Observation};
use crate::source::{self, Literals, Parsed, Trouble};
use crate::walk;

/// One live document and everything that was observed in it.
#[derive(Clone, Debug)]
pub struct Document {
    /// Relative to the project's root, as findings name it.
    pub rel: PathBuf,
    /// The file's text, empty where it could not be read. `parsed` then carries the reason.
    pub text: String,
    /// Its prose and its scopes, as the parser for its suffix found them.
    pub parsed: Parsed,
    /// What the scan observed in its prose, each at its line, in the scan's order.
    pub observations: Vec<Located>,
    /// How its string literals were read: `Data` only under the checker's own source.
    pub literals: Literals,
}

impl Document {
    /// Every text the model holds is parsed and scanned here, so that all readers treat it alike.
    /// `rel` and `checker` are relative to the project's root.
    fn scanned(rel: PathBuf, text: String, checker: &[&Path]) -> Self {
        let literals = if rel.extension().is_some_and(|e| e == "rs")
            && checker.iter().any(|dir| rel.starts_with(dir))
        {
            Literals::Data
        } else {
            Literals::Prose
        };
        let parsed = source::parse(&rel, &text, literals);
        let observations = scan::scan(&parsed);
        Self {
            rel,
            text,
            parsed,
            observations,
            literals,
        }
    }

    fn unreadable(rel: PathBuf, trouble: Trouble) -> Self {
        Self {
            rel,
            text: String::new(),
            parsed: Parsed {
                trouble: Some(trouble),
                ..Parsed::default()
            },
            observations: Vec::new(),
            literals: Literals::Prose,
        }
    }

    /// Whether its path ends in `.md`.
    pub fn is_markdown(&self) -> bool {
        self.rel.extension().is_some_and(|e| e == "md")
    }

    /// Whether only its comments are read, per `design@model@comments-of-configuration-files`.
    pub(crate) fn is_configuration(&self) -> bool {
        self.rel
            .extension()
            .is_some_and(|e| e == "toml" || e == "yml" || e == "yaml")
    }

    /// The prose on a file line, or `None` for a line of code.
    pub fn prose_line(&self, line: u32) -> Option<&str> {
        self.parsed.prose.iter().find_map(|region| {
            region
                .lines
                .iter()
                .position(|&n| n == line)
                .and_then(|i| region.text.split('\n').nth(i))
        })
    }

    /// Every file line that carries prose, in order.
    pub fn prose_lines(&self) -> Vec<u32> {
        let mut out: Vec<u32> = self
            .parsed
            .prose
            .iter()
            .flat_map(|r| r.lines.iter().copied())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Each observation `f` maps to `Some`, with the line it sits on, in the scan's order.
    pub fn observations_of<'a, T: 'a>(
        &'a self,
        f: impl Fn(&'a Observation) -> Option<T> + 'a,
    ) -> impl Iterator<Item = (u32, T)> + 'a {
        self.observations
            .iter()
            .filter_map(move |l| f(&l.what).map(|t| (l.line, t)))
    }
}

/// Every live document of one tree.
///
/// Built once per run and handed to every check. A check receives it and returns findings without
/// reading files, so it can be tested against a model assembled in memory. See
/// `design@check@model-then-checks`.
#[derive(Clone, Debug)]
pub struct Model {
    root: PathBuf,
    docs: Vec<Document>,
    /// Git's listing of the project: every tracked file and every untracked one that no ignore rule
    /// covers. The survey answers from it what exists, since asking Git twice in one run could give
    /// two answers. Empty in a model assembled in memory.
    listing: Vec<PathBuf>,
    /// The listing's symlinks and gitlinks, which are no documents.
    links: Vec<crate::git::Entry>,
    /// The part of the listing git does not track. A model assembled in memory carries none.
    untracked: HashSet<PathBuf>,
    /// The checker's own directories as the summary names them, project-relative inside the root
    /// and absolute otherwise.
    checker_sources: Vec<PathBuf>,
    /// The changelog crates, read from each component's `Cargo.toml` before the walk, since they
    /// decide whether the assembled changelog is a generated file. See `crate::changelogs::crates`.
    /// Empty where the manifest declares no `[changelog]`, and in a model assembled in memory until
    /// the caller sets it.
    changelog_crates: crate::changelogs::Crates,
}

/// Whether `rel` lies under .knowledge-architect/history/. The quotations there stay in the
/// listing, so that they can be found, and neither define nor cite current knowledge.
// `kept_paths` of `path@cli@src/cli/history.rs` spells this directory too.
pub fn historical_excerpt(rel: &Path) -> bool {
    rel.strip_prefix(".knowledge-architect/history")
        .is_ok_and(|suffix| {
            suffix
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
                && !suffix.as_os_str().is_empty()
        })
}

/// Whether `rel`, relative to the project, lies under the `material/` of a working document. Such a
/// file defines nothing and is not walked. It stays in the listing, so a link to it resolves.
pub fn work_material(rel: &Path) -> bool {
    crate::work::place(rel).is_some_and(|p| p.material)
}

/// The checker's directories as the summary names them: project-relative inside the root, canonical
/// outside it, and as given if they cannot be canonicalised.
fn named_checker_sources(
    canonical_root: &Path,
    checkers: &[(&Path, Option<PathBuf>)],
) -> Vec<PathBuf> {
    checkers
        .iter()
        .map(|(given, canonical)| {
            let c = canonical.clone().unwrap_or_else(|| given.to_path_buf());
            c.strip_prefix(canonical_root)
                .map(Path::to_path_buf)
                .unwrap_or(c)
        })
        .collect()
}

/// The checker's directories for one tree, in two lists. The first holds those inside the project,
/// project-relative, for [`Model::from_documents_under`]. The second holds all of them as
/// [`Model::build`] names them, so that `check --staged` prints the same `checker source:` line as
/// `check`.
///
/// A directory outside the project, such as the registry copy of a published binary's source,
/// matches no document and is still named.
///
/// # Errors
///
/// Returns an error when `root` cannot be canonicalised, such as a path that does not exist. A
/// checker directory that cannot be canonicalised is no error. It is named and matches nothing.
pub fn snapshot_checker_dirs(
    root: &Path,
    checker: &[&Path],
) -> std::io::Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let canonical_root = root.canonicalize()?;
    let checkers: Vec<(&Path, Option<PathBuf>)> = checker
        .iter()
        .map(|p| (*p, p.canonicalize().ok()))
        .collect();
    let inside = checkers
        .iter()
        .filter_map(|(_, c)| c.as_ref()?.strip_prefix(&canonical_root).ok())
        .map(Path::to_path_buf)
        .collect();
    Ok((inside, named_checker_sources(&canonical_root, &checkers)))
}

impl Model {
    /// Read and scan a project, as its own manifest declares it.
    ///
    /// `checker_sources` are the directories the libraries of the running binary were compiled
    /// from. A Rust file under one has its string literals read as data, per
    /// `design@check@checker-source-literals-are-data`. For how a binary gets the list see
    /// `design@check@checker-directories-are-compiled-in`. A caller checking a project the checker
    /// is no part of passes none.
    ///
    /// A directory exempts files only if it lies inside the project. A project kept inside such a
    /// directory, such as a mock, is read like any other. Paths are canonicalised first, so a
    /// symlinked checkout works. A directory that does not exist exempts nothing and is still named
    /// in the summary.
    ///
    /// # Errors
    ///
    /// Returns an error when the manifest's root cannot be canonicalised, or when Git cannot give
    /// its listing: no `git` on the path, a root outside a Git worktree, or a `git ls-files` that
    /// exits non-zero. A walked file that cannot be read is no error. It is kept as a document with
    /// no text, carrying the reason as its [`Trouble`], so a check reports it.
    pub fn build(manifest: &Manifest, checker_sources: &[&Path]) -> std::io::Result<Self> {
        let root = manifest.root();
        let (inside, checker_sources) = snapshot_checker_dirs(root, checker_sources)?;
        let checker: Vec<_> = inside.iter().map(PathBuf::as_path).collect();
        let walk_config = manifest.walk();
        // Without Git, or outside a worktree, this is an error. An empty listing would let a run
        // that checked nothing report a clean project.
        let (entries, untracked) = crate::git::entries(root)?;
        let untracked: HashSet<PathBuf> = untracked.into_iter().collect();
        let mut listing: Vec<PathBuf> = entries.iter().map(|e| e.rel.clone()).collect();
        // The walk reads neither a symlink nor a gitlink, and `tree` reports each.
        let files: Vec<PathBuf> = entries
            .iter()
            .filter(|e| e.kind == crate::git::EntryKind::File)
            .map(|e| e.rel.clone())
            .collect();
        let links: Vec<crate::git::Entry> = entries
            .into_iter()
            .filter(|e| e.kind != crate::git::EntryKind::File)
            .collect();
        // What leaves the walk. `path@check@src/commands/history/tree.rs` repeats this list for the
        // index and for a commit, so change both.
        let changelog_crates =
            crate::changelogs::changelog_crates(manifest, &files, &|rel: &Path| {
                std::fs::read_to_string(root.join(rel))
            });
        let mut generated = crate::index::generated_paths(manifest, &changelog_crates, &listing);
        let retired = crate::index::register_index_paths(manifest, &listing);
        // Git still lists a file that was deleted and not staged. Forget a retired index that is
        // gone, since migration removes it without staging. A missing authored file stays, so that
        // it is reported.
        listing.retain(|rel| {
            !retired.contains(rel)
                || !root
                    .join(rel)
                    .symlink_metadata()
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        });
        generated.extend(retired);
        generated.extend(crate::entity::Anchors::of(manifest, &listing).subject_material(&listing));
        // The listing keeps these files, so a link to one resolves.
        generated.extend(
            files
                .iter()
                .filter(|f| work_material(f) || historical_excerpt(f))
                .cloned(),
        );
        let live = walk::live_files(root, walk_config, &files, &generated);
        let docs = on_several_threads(&live, |path| {
            let rel = path.strip_prefix(root).unwrap_or(path).to_path_buf();
            match std::fs::read_to_string(path) {
                Ok(text) => Document::scanned(rel, text, &checker),
                // Keep a file that cannot be read, empty and carrying the reason. If it were
                // dropped, its citations would be checked by nothing and the run would still pass.
                // One byte of Windows-1252, such as a pasted dash, is enough. So is a tracked file
                // deleted and not yet staged.
                Err(e) => Document::unreadable(rel, unread(&e)),
            }
        });
        Ok(Self {
            root: root.to_path_buf(),
            docs,
            listing,
            links,
            untracked,
            checker_sources,
            changelog_crates,
        })
    }

    /// Git's listing of the project, project-relative, before any exclusion by the manifest. The
    /// survey answers from it whether a path exists. Empty for a model assembled in memory.
    pub fn listing(&self) -> &[PathBuf] {
        &self.listing
    }

    /// The files of the listing git does not track, project-relative.
    pub fn untracked(&self) -> &HashSet<PathBuf> {
        &self.untracked
    }

    /// The listing's symlink and gitlink entries, each a phase-2 finding.
    pub(crate) fn links(&self) -> &[crate::git::Entry] {
        &self.links
    }

    /// The checker's own directories as the summary names them, empty if the caller passed none.
    pub fn checker_sources(&self) -> &[PathBuf] {
        &self.checker_sources
    }

    /// How many walked Rust files lie under the checker's own directories, their literals read as
    /// data.
    ///
    /// Zero in a checkout that holds the tool means that the binary was compiled elsewhere or that
    /// a crate moved since. The tool's test strings are then being read as citations. See
    /// `design@check@checker-directories-are-compiled-in`.
    pub fn checker_files(&self) -> usize {
        self.docs
            .iter()
            .filter(|d| d.literals == Literals::Data)
            .count()
    }

    /// A model assembled from texts rather than from a checkout.
    ///
    /// Every text counts as a walked document, except the material of working documents and
    /// historical excerpts, which are dropped. The model has no listing. It has no changelog crates
    /// either, whatever a manifest declares, so the changelog checks judge nothing until the caller
    /// sets them with [`Model::set_changelog_crates`].
    pub fn from_documents(docs: Vec<(PathBuf, String)>) -> Self {
        Self::from_documents_under(docs, &[])
    }

    /// Like [`Model::from_documents`], with the checker's own directories named.
    ///
    /// They are project-relative, unlike those given to [`Model::build`], since there is no
    /// checkout to resolve them against. A Rust file under one has its string literals read as
    /// data. `commits` needs this, since it would otherwise read the tool's own test strings as
    /// citations in every commit.
    pub fn from_documents_under(docs: Vec<(PathBuf, String)>, checker: &[&Path]) -> Self {
        let docs: Vec<_> = docs
            .into_iter()
            .filter(|(rel, _)| !historical_excerpt(rel) && !work_material(rel))
            .collect();
        let docs = on_several_threads(&docs, |(rel, text)| {
            Document::scanned(rel.clone(), text.clone(), checker)
        });
        Self {
            root: PathBuf::new(),
            docs,
            listing: Vec::new(),
            links: Vec::new(),
            untracked: HashSet::new(),
            checker_sources: checker.iter().map(|p| p.to_path_buf()).collect(),
            changelog_crates: Default::default(),
        }
    }

    /// The changelog crates of the tree the model was built from, and what kept a component's
    /// `Cargo.toml` from being read.
    pub fn changelog_crates(&self) -> &crate::changelogs::Crates {
        &self.changelog_crates
    }

    /// Set the changelog crates of a model assembled from texts. Read them from the same tree with
    /// [`changelog_crates`](crate::changelogs::changelog_crates).
    pub fn set_changelog_crates(&mut self, crates: crate::changelogs::Crates) {
        self.changelog_crates = crates;
    }

    /// Add a document the caller could not read, empty and carrying the reason, as [`Model::build`]
    /// keeps one. `tree` reports it and the run stops there. If it were left out, nobody would
    /// learn that its citations went unchecked.
    ///
    /// `trouble` is the cause the finding names. For a file of a commit or of the index, use
    /// [`Trouble::NoBlob`] where Git does not hold the object and [`Trouble::NotUtf8`] where its
    /// bytes are not UTF-8, since each needs its own repair.
    pub fn push_unreadable(&mut self, rel: PathBuf, trouble: Trouble) {
        self.docs.push(Document::unreadable(rel, trouble));
    }

    /// The project's root, as the manifest gave it to [`Model::build`]; empty for a model
    /// assembled from text.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every live document, one per walked file, a file that could not be read included.
    pub fn documents(&self) -> &[Document] {
        &self.docs
    }

    /// The dump of [`Model::canonical_with`] with no row of an extension.
    #[cfg(test)]
    pub(crate) fn canonical(&self) -> String {
        self.canonical_with(&[])
    }

    /// The observations as text, one per line: `path<TAB>line<TAB>kind<TAB>value`, in document and
    /// line order, with each extension's rows merged in. On a shared line an extension's rows come
    /// first. Bare names and plain words are left out, since they would list most of the prose. A
    /// person reads it to find out why a check does not see something.
    ///
    /// # Panics
    ///
    /// If a row names a document the model does not have.
    pub fn canonical_with(&self, extra: &[DumpRow]) -> String {
        // Sorted by document, line, source and the order within the source. An extension's rows
        // have source 0 and the model's own 1.
        let mut rows: Vec<(usize, u32, u8, usize, String)> = Vec::new();
        for (i, doc) in self.docs.iter().enumerate() {
            let rel = slashed(&doc.rel);
            for (k, Located { line, what }) in doc.observations.iter().enumerate() {
                let (kind, value) = describe(what);
                if kind.is_empty() {
                    continue;
                }
                rows.push((i, *line, 1, k, format!("{rel}\t{line}\t{kind}\t{value}\n")));
            }
        }
        for (k, row) in extra.iter().enumerate() {
            let rel = slashed(&self.docs[row.doc].rel);
            rows.push((
                row.doc,
                row.line,
                0,
                k,
                format!("{rel}\t{}\t{}\t{}\n", row.line, row.kind, row.value),
            ));
        }
        rows.sort_by_key(|r| (r.0, r.1, r.2, r.3));
        rows.into_iter().map(|r| r.4).collect()
    }
}

/// The most threads that read documents. More gained little and used more processor time, per
/// `design@model@documents-read-on-several-threads`.
const MOST_THREADS: usize = 8;

/// How many documents make another thread worth starting. Most mock projects have fewer.
const DOCUMENTS_FOR_A_THREAD: usize = 16;

/// `read` of each item, in the order of the items. It may run on several threads at once, so its
/// result has to depend on its item alone.
///
/// # Panics
///
/// If `read` panics, with the same message.
fn on_several_threads<T: Sync, R: Send>(items: &[T], read: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(MOST_THREADS)
        .min(items.len() / DOCUMENTS_FOR_A_THREAD);
    if threads < 2 {
        return items.iter().map(read).collect();
    }
    // Each thread takes the next item that nobody has taken. A fixed share would leave some waiting
    // for the one with the largest files.
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let work = || {
            let mut own = Vec::new();
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(index) else {
                    return own;
                };
                own.push((index, read(item)));
            }
        };
        let started: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        started
            .into_iter()
            .flat_map(|thread| {
                thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    done.sort_unstable_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

/// Why a walked file could not be read. Each cause needs its own repair, per
/// `design@check@finding-names-the-repair`. `Missing` is a tracked file deleted and not yet staged,
/// and `DirectoryInPlace` one replaced by a directory.
fn unread(e: &std::io::Error) -> Trouble {
    use std::io::ErrorKind;
    match e.kind() {
        ErrorKind::NotFound => Trouble::Missing,
        ErrorKind::IsADirectory => Trouble::DirectoryInPlace,
        ErrorKind::InvalidData => Trouble::NotText {
            error: e.to_string(),
        },
        _ => Trouble::Unreadable {
            error: e.to_string(),
        },
    }
}

/// One row an extension adds to the canonical dump: the document by its index in the model,
/// the line, the kind and the value.
pub struct DumpRow {
    /// The document's index in [`Model::documents`].
    pub doc: usize,
    /// The one-based line the row sits on.
    pub line: u32,
    /// The row's kind, the dump's third column.
    pub kind: &'static str,
    /// The row's value, the dump's fourth column.
    pub value: String,
}

/// `(kind, value)` for the dump. An observation with an empty kind is left out.
fn describe(what: &Observation) -> (&'static str, String) {
    match what {
        Observation::Heading { level, text } => ("heading", format!("{level} {text}")),
        // The dump says where a slug sits. Whether that site defines it is the entity table's
        // decision.
        Observation::SlugDef { id, site } => (
            "slug-def",
            match site {
                crate::scan::SlugSite::Heading(level) => format!("{id} heading-{level}"),
                crate::scan::SlugSite::Cell => format!("{id} cell"),
                crate::scan::SlugSite::LineHead => format!("{id} line-head"),
                crate::scan::SlugSite::Inline => format!("{id} inline"),
            },
        ),
        // As written, so a dumped row can be grepped for in the tree it came from.
        Observation::Span(span) => ("span", span.clone()),
        Observation::UnanchoredPath(span) => ("unanchored-path", span.clone()),
        Observation::WrappedSpan(span) => ("wrapped-span", span.clone()),
        Observation::Link(target) => ("link", target.clone()),
        // `beside-issue` tells why the lint stayed silent.
        Observation::UnquotedReference {
            token,
            beside_issue,
        } => (
            "unquoted-reference",
            if *beside_issue {
                format!("{token} beside-issue")
            } else {
                token.clone()
            },
        ),
        // Left out, since these would list most of the prose. Either matters only where the entity
        // table defines its id.
        Observation::BareName(_) | Observation::PlainWord(_) => ("", String::new()),
    }
}

#[cfg(test)]
mod project;

#[cfg(test)]
mod tests {
    use super::project::Project;
    use super::*;

    /// Findings and dumps come in the order of the documents, so a result in another place would make
    /// a report differ from run to run. The first items take longest, so a thread that took one
    /// finishes after those that took later ones.
    #[test]
    fn several_threads_give_each_result_at_the_place_of_its_item() {
        let items: Vec<u64> = (0..200).collect();
        let read = |&item: &u64| {
            std::thread::sleep(std::time::Duration::from_millis(20u64.saturating_sub(item)));
            item * 2
        };
        let expected: Vec<u64> = items.iter().map(|item| item * 2).collect();
        assert_eq!(on_several_threads(&items, read), expected);
        assert_eq!(on_several_threads(&items[..3], read), expected[..3]);
        assert_eq!(on_several_threads(&items[..0], read), Vec::<u64>::new());
    }

    /// A file whose text is lost has to keep its own reason among documents that several threads read.
    #[test]
    fn a_large_project_keeps_each_document_with_its_own_text() {
        let dir = tempfile::TempDir::with_prefix("klarch-threads-").unwrap();
        let root = dir.path();
        crate::git::init_repository(root).unwrap();
        let manifest = Manifest::parse(
            root,
            "[project]\nhandbook = 'v1'\nchecker-version = 'fixture'\nname = 'a-project'\n\
             components = []\n[agents]\nharness = []\n[walk]\nskip-dirs = []\nskip-files = []\n",
        )
        .unwrap();
        for i in 0..100 {
            std::fs::write(root.join(format!("f{i}.rs")), format!("// text {i}\n")).unwrap();
        }
        std::fs::write(root.join("f50.rs"), b"// \x96\n").unwrap();
        let model = Model::build(&manifest, &[]).unwrap();
        for i in 0..100 {
            let rel = PathBuf::from(format!("f{i}.rs"));
            let doc = model.documents().iter().find(|d| d.rel == rel).unwrap();
            if i == 50 {
                assert!(matches!(doc.parsed.trouble, Some(Trouble::NotText { .. })));
            } else {
                assert_eq!(doc.parsed.prose[0].text.trim(), format!("text {i}"));
            }
        }
    }

    /// The checkout, the index and a model in memory must agree on definitions and links. Both
    /// components define the same id, so a key without its anchor would merge the two. The string
    /// in `left` belongs to the checker and is data, while the same string in `right` is a
    /// citation.
    #[test]
    fn disk_and_memory_agree_on_scoped_records_and_citations() {
        use crate::entity::{Anchors, Entities, Kind};
        use crate::records::{edges, records, Inbound};

        let dir = tempfile::TempDir::with_prefix("klarch-records-").unwrap();
        let root = dir.path();
        crate::git::init_repository(root).unwrap();
        let mut project = Project::new(root, "a-project", &["left", "right"], "");
        let rust = "fn f() { report(\"see `design@left@same-name`\"); }\n";
        for (here, other) in [("left", "right"), ("right", "left")] {
            project.entry(
                ("design", here, "same-name"),
                "Local",
                &[("design", other, "same-name")],
            );
            project.source(Path::new(here).join("src/lib.rs"), rust);
        }
        let (manifest, docs) = project.into_sources();
        for (rel, text) in &docs {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let disk = Model::build(&manifest, &[&root.join("left")]).unwrap();
        // Change the checkout after staging. A snapshot that read a live file would lose the edge
        // from right to left.
        crate::git::stage_edition(root, &docs, &[]).unwrap();
        std::fs::write(root.join("right/docs/design/general.md"), "# Removed\n").unwrap();
        let paths: Vec<_> = docs.iter().map(|(rel, _)| rel.clone()).collect();
        let staged = crate::git::blobs(root, crate::git::Source::Index, &paths).unwrap();
        let staged =
            Model::from_documents_under(staged.into_iter().collect(), &[Path::new("left")]);
        let memory = Model::from_documents_under(docs, &[Path::new("left")]);
        assert_eq!(disk.canonical(), memory.canonical());
        assert_eq!(staged.canonical(), memory.canonical());
        let kind = Kind::new("design");
        let read = |model: &Model| {
            let anchors = if model.listing().is_empty() {
                Anchors::of(&manifest, model.documents().iter().map(|d| &d.rel))
            } else {
                Anchors::of(&manifest, model.listing())
            };
            let entities = Entities::build(model, &anchors);
            let inbound = Inbound::build(model, &anchors);
            (
                records(model, &anchors, &entities, &kind),
                edges(model, &anchors, &entities, std::slice::from_ref(&kind)),
                inbound.of(&kind, "left", "same-name"),
                inbound.of(&kind, "right", "same-name"),
            )
        };
        let observed = read(&disk);
        assert_eq!(observed, read(&memory));
        assert_eq!(observed, read(&staged));
        let edited = Model::build(&manifest, &[&root.join("left")]).unwrap();
        assert!(read(&edited).1.is_empty());
        let (rows, links, left, right) = observed;
        assert_eq!(links.len(), 2);
        assert_eq!(rows.len(), 2);
        for (row, anchor) in rows.iter().zip(["left", "right"]) {
            assert_eq!(row.anchor, anchor);
            assert_eq!(row.id, "same-name");
        }
        assert_eq!(left.len(), 2);
        assert_eq!(left[0].file, Path::new("right/docs/design/general.md"));
        assert_eq!(left[1].file, Path::new("right/src/lib.rs"));
        assert_eq!(right.len(), 1);
        assert_eq!(right[0].file, Path::new("left/docs/design/general.md"));
    }

    #[test]
    fn an_extension_s_dump_row_names_its_document() {
        let model = Model::from_documents(
            ["docs", "notes"]
                .map(|dir| (Path::new(dir).join("a.md"), String::new()))
                .to_vec(),
        );
        let row = DumpRow {
            doc: 1,
            line: 3,
            kind: "k",
            value: "v".to_string(),
        };
        assert_eq!(model.canonical_with(&[row]), "notes/a.md\t3\tk\tv\n");
    }

    #[test]
    fn material_is_every_file_under_a_working_document_s_material_directory_alone() {
        let p = "docs/work/a-plan";
        for (rel, material) in [
            (format!("{p}/material/notes.md"), true),
            (format!("{p}/material/transcripts/1.txt"), true),
            (format!("{p}/material/previous/old-plan/README.md"), true),
            (format!("{p}/material/image.png"), true),
            (format!("{p}/README.md"), false),
            (format!("{p}/design.md"), false),
            (format!("{p}/a-step/README.md"), false),
            ("docs/work/index.md".to_string(), false),
            ("docs/design/material/notes.md".to_string(), false),
            ("material/notes.md".to_string(), false),
        ] {
            assert_eq!(work_material(Path::new(&rel)), material, "{rel}");
        }
    }

    /// A cause has two texts. The first says what happened and must not name the repair, which is
    /// the second.
    #[test]
    fn a_file_the_working_tree_will_not_give_is_told_the_repair_of_its_cause() {
        use std::io::{Error, ErrorKind};
        let error = |kind: ErrorKind| Error::from(kind).to_string();
        let cases = [
            (ErrorKind::NotFound, Trouble::Missing),
            (ErrorKind::IsADirectory, Trouble::DirectoryInPlace),
            (
                ErrorKind::InvalidData,
                Trouble::NotText {
                    error: error(ErrorKind::InvalidData),
                },
            ),
            (
                ErrorKind::PermissionDenied,
                Trouble::Unreadable {
                    error: error(ErrorKind::PermissionDenied),
                },
            ),
        ];
        for (kind, cause) in cases {
            let trouble = unread(&Error::from(kind));
            assert_eq!(trouble, cause, "{kind:?}");
            let (what, _) = trouble.texts();
            for word in ["stage", "restore", "re-encode", "make it"] {
                assert!(!what.contains(word), "{kind:?}: {what}");
            }
        }
    }

    // The checker reads no string literal of its own source, per
    // `design@check@checker-source-literals-are-data`, so the fixtures here spell their citations
    // whole.

    #[test]
    fn a_model_can_be_assembled_without_a_checkout() {
        let model = Model::from_documents(vec![
            (
                PathBuf::from("docs/design/a.md"),
                "### `##a-slug` **The statement.**\n".to_string(),
            ),
            (
                PathBuf::from("src/b.rs"),
                "/// see `design@a-component@a-slug`\nfn f() {}\n".to_string(),
            ),
        ]);
        assert_eq!(model.documents().len(), 2);
        let dump = model.canonical();
        assert!(dump.contains("docs/design/a.md\t1\tslug-def\ta-slug heading-3"));
        assert!(dump.contains("src/b.rs\t1\tspan\tdesign@a-component@a-slug"));
    }

    /// A dumped value has to be found in the file its row names. Joining the parts of a citation in
    /// the wrong order once broke that for every qualified reference, and no test read the value.
    #[test]
    fn a_reference_dumps_as_it_is_written() {
        let written = "`path@a-component@docs/design/a.md`";
        let model = Model::from_documents(vec![(
            PathBuf::from("src/b.rs"),
            format!("/// see {written}\nfn f() {{}}\n"),
        )]);
        let dump = model.canonical();
        let value = "path@a-component@docs/design/a.md";
        assert!(
            dump.contains(&format!("src/b.rs\t1\tspan\t{value}")),
            "dumped as written: {dump}"
        );
        assert!(written.contains(value), "the value greps in its source");
    }

    /// A span that names a path without its anchor has a kind of its own. A span with a hash sign
    /// and a bare `R15` are no observation at all.
    #[test]
    fn an_unanchored_path_dumps_as_its_own_kind() {
        let model = Model::from_documents(vec![(
            PathBuf::from("src/b.rs"),
            "/// see `docs/design/a.md` and `a-component#a-slug` and R15\nfn f() {}\n".to_string(),
        )]);
        let dump = model.canonical();
        assert!(
            dump.contains("src/b.rs\t1\tunanchored-path\tdocs/design/a.md\n"),
            "{dump}"
        );
        assert!(!dump.contains("a-slug"), "{dump}");
        assert!(!dump.contains("R15"), "{dump}");
    }

    #[test]
    fn a_heading_is_read_from_prose_and_never_from_code() {
        let model = Model::from_documents(vec![
            (PathBuf::from("a.md"), "# A heading\n".to_string()),
            (
                PathBuf::from("a.rs"),
                "/// # A heading\nfn f() {}\n".to_string(),
            ),
            (
                PathBuf::from("b.rs"),
                "fn f() {\n    let s = \"# A heading\";\n}\n".to_string(),
            ),
        ]);
        // The text of a doc comment is Markdown too, so its heading counts. A string bound to a
        // name is data whatever it spells.
        let headings: Vec<usize> = model
            .documents()
            .iter()
            .map(|d| {
                d.observations
                    .iter()
                    .filter(|l| matches!(l.what, Observation::Heading { .. }))
                    .count()
            })
            .collect();
        assert_eq!(headings, vec![1, 1, 0]);
    }

    /// `commits` builds a model from Git objects, so it has no checkout to resolve a directory
    /// against. If the directory were ignored, the tool's own test strings would make every commit
    /// fail.
    #[test]
    fn a_stated_checker_directory_reads_its_rust_literals_as_data() {
        // Unbound on purpose. A literal bound to a name is data in either mode, per
        // `design@model@parsers-find-the-prose-in-source-files`, so it would pass whichever mode the model chose.
        let source = "fn f() {\n    report(\"see `design@a-component@a-slug`\");\n}\n";
        let docs = vec![
            (
                PathBuf::from("tools/knowledge/src/a.rs"),
                source.to_string(),
            ),
            (PathBuf::from("crates/engine/src/b.rs"), source.to_string()),
        ];
        let told = Model::from_documents_under(docs.clone(), &[Path::new("tools/knowledge")]);
        let dump = told.canonical();
        assert!(
            !dump.contains("tools/knowledge/src/a.rs"),
            "the tool's own literal is data: {dump}"
        );
        assert!(
            dump.contains("crates/engine/src/b.rs\t2\tspan\tdesign@a-component@a-slug"),
            "every other file's is a claim: {dump}"
        );
        assert_eq!(told.checker_files(), 1);
        assert_eq!(told.checker_sources(), [PathBuf::from("tools/knowledge")]);

        // Without a stated directory every literal is prose.
        let untold = Model::from_documents(docs);
        assert!(
            untold.canonical().contains("tools/knowledge/src/a.rs"),
            "{}",
            untold.canonical()
        );
        assert_eq!(untold.checker_files(), 0);
    }

    /// The tool's source spans one component per library, so every directory counts and not only
    /// the first.
    #[test]
    fn each_stated_checker_directory_reads_its_rust_literals_as_data() {
        let source = "fn f() {\n    report(\"see `design@a-component@a-slug`\");\n}\n";
        let docs = vec![
            (PathBuf::from("tools/core/src/a.rs"), source.to_string()),
            (
                PathBuf::from("tools/extension/src/b.rs"),
                source.to_string(),
            ),
            (PathBuf::from("crates/engine/src/c.rs"), source.to_string()),
        ];
        let told = Model::from_documents_under(
            docs,
            &[Path::new("tools/core"), Path::new("tools/extension")],
        );
        let dump = told.canonical();
        assert!(!dump.contains("tools/core/src/a.rs"), "{dump}");
        assert!(!dump.contains("tools/extension/src/b.rs"), "{dump}");
        assert!(dump.contains("crates/engine/src/c.rs"), "{dump}");
        assert_eq!(told.checker_files(), 2);
    }

    #[test]
    fn a_prose_line_reports_the_file_line_it_came_from() {
        // A finding takes its line number from here.
        let model = Model::from_documents(vec![(
            PathBuf::from("a.rs"),
            "/// one\n// two\nfn f() {}\n".to_string(),
        )]);
        let doc = &model.documents()[0];
        assert_eq!(doc.prose_line(1), Some("one"));
        assert_eq!(doc.prose_line(2), Some("two"));
        assert_eq!(doc.prose_line(3), None, "a line of code carries no prose");
        assert_eq!(doc.prose_lines(), vec![1, 2]);
    }
}
