//! The model: every live document, read once, scanned once.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::finding::slashed;
use crate::manifest::Manifest;
use crate::scan::{self, Located, Observation};
use crate::source::{self, Literals, Parsed, Trouble};
use crate::walk;

/// One live document and everything that was observed in it.
#[derive(Clone, Debug)]
pub struct Document {
    /// Repository-relative, which is how every finding and every generated file names it.
    pub rel: PathBuf,
    /// The file as it is on disk.
    pub text: String,
    /// Its prose and its scopes, as the parser for its suffix found them.
    pub parsed: Parsed,
    /// What the scan observed in its prose, each at its line, in the scan's order.
    pub observations: Vec<Located>,
    /// How its string literals were read: `Data` only under the checker's own source.
    pub literals: Literals,
}

impl Document {
    /// All successful reads start from a project-relative path and the checker
    /// directories relative to that same root. Parsing and scanning stay together.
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

    /// The prose on a file line, where that line carries any.
    ///
    /// A line of code has none, which is the point: a check asking what a line says is asking
    /// about prose, and the answer for code is that there is nothing to read.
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

/// Every live document in one checkout.
///
/// Built once per run and handed to every check. A check receives this and returns findings:
/// it does not read files, so the tree is walked once and a check can be tested against a
/// model assembled in memory.
#[derive(Clone, Debug)]
pub struct Model {
    root: PathBuf,
    docs: Vec<Document>,
    /// Git's live listing of the project, project-relative and unfiltered: every tracked file
    /// plus every untracked file the ignore rules do not cover.
    ///
    /// Kept beside the documents because the survey answers what exists out of it, and asking
    /// git twice in one run would let the two answers disagree. A model assembled in memory
    /// carries none.
    listing: Vec<PathBuf>,
    /// The listing's symlink and gitlink entries, which the walk reads through neither.
    links: Vec<crate::git::Entry>,
    /// The part of the listing git does not track. A model assembled in memory carries none.
    untracked: HashSet<PathBuf>,
    /// The checker's own directories as the summary names them: each relative to the root when
    /// it sits under it, absolute otherwise, empty when the caller passed none.
    checker_sources: Vec<PathBuf>,
    /// The markdown files of the installer's namespace, parsed and scanned like a document, and
    /// walked by no check: they define the entities of the installed skills, agents and primer,
    /// per `design@model@installed-entities-from-the-tree`; no reference in them is read but where
    /// a glob of `[walk.citation-free] entries` matches one, for that level's findings alone. A file the caller could not read as text is left out: the last phase judges
    /// the bytes, and reports it.
    installed: Vec<Document>,
    /// The changelog crates, read from each Component's `Cargo.toml` before the walk, since they
    /// decide whether the assembled file is a generated path, as `crate::changelogs::crates` says;
    /// empty where the manifest declares no `[changelog]`, and in a model assembled in memory until
    /// the caller sets it.
    changelog_crates: crate::changelogs::Crates,
}

/// Each file parsed as markdown prose, as a file outside the walk read for its definitions is.
fn parsed_prose(files: Vec<(PathBuf, String)>) -> Vec<Document> {
    files
        .into_iter()
        .map(|(rel, text)| Document::scanned(rel, text, &[]))
        .collect()
}

/// Historical quotations stay in the file listing for retrieval but
/// do not define or cite current project knowledge.
pub fn historical_excerpt(rel: &Path) -> bool {
    rel.strip_prefix(".knowledge-architect/history")
        .is_ok_and(|suffix| {
            suffix
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
                && !suffix.as_os_str().is_empty()
        })
}

/// Whether the file `rel` is material of a plan: any file under a plan's `material/`, where the
/// project has the anchor `plans`. Material adds no definitions and leaves the content walk
/// entirely; it stays in the listing, so a link into it still resolves. `rel` is
/// project-relative: any other path is never material.
pub fn plan_material(manifest: &Manifest, rel: &Path) -> bool {
    manifest.plans() && crate::plan::place(rel).is_some_and(|p| p.material)
}

/// The checker's directories as the summary block names them: project-relative where one sits
/// inside the canonical root, as given or canonical otherwise.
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

/// The checker's directories for a working tree or snapshot: those inside the project,
/// project-relative, which [`Model::from_documents_under`] matches a document's path against,
/// and every one as [`Model::build`] names it in the summary block, so `check --staged` prints
/// the same `checker source:` line as `check`. A directory outside the project, such as the
/// registry copy of a published binary's source, holds no file of the project's tree, so it
/// matches nothing and is still named.
///
/// # Errors
///
/// Returns an error when `root` cannot be canonicalised, such as a path that does not exist. A
/// checker directory that cannot be canonicalised is no error: it is named and matches nothing.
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
    /// `checker_sources` are the directories of the checker's own source, one per Component
    /// the running binary is built from. A file under one is parsed with its string literals as
    /// data, per `design@check@checker-source-literals-are-data`; every other file reads
    /// them as prose. The binary passes the compile-time locations its libraries export, per
    /// `design@check@checker-directories-are-compiled-in`, and a library caller checking a tree
    /// the checker is no part of passes none. The root and the
    /// compiled paths are canonicalised before the prefix test, so a symlinked checkout does
    /// not defeat it; a symlink inside the tree is not followed. A compiled path that resolves
    /// to nothing exempts nothing and is still named, so the summary can say so. **A directory
    /// exempts files only when it sits inside the tree being checked.** A tree that sits inside it
    /// instead, such as a project an extension's crate keeps as a mock, is a foreign project
    /// whose every literal is prose. Only a Rust file is marked `Data`: markdown has no
    /// literals, and `checker_files` counts what the mode changed.
    ///
    /// # Errors
    ///
    /// Returns an error when the manifest's root cannot be canonicalised, or when git cannot give
    /// its listing: no `git` on the path, a root outside a git worktree, or a `git ls-files` that
    /// exits non-zero. A walked file that cannot be read is no error: it is kept as a document
    /// with no text, carrying the reason as its [`Trouble`], so a check reports it.
    pub fn build(manifest: &Manifest, checker_sources: &[&Path]) -> std::io::Result<Self> {
        let root = manifest.root();
        let (inside, checker_sources) = snapshot_checker_dirs(root, checker_sources)?;
        let checker: Vec<_> = inside.iter().map(PathBuf::as_path).collect();
        let walk_config = manifest.walk();
        let mut docs = Vec::new();
        // Git is the walk. No `git` on the path and a directory outside a worktree are both
        // errors naming the reason, never an empty listing: a project reported as holding no
        // document is a run that checked nothing and said it was clean.
        let (entries, untracked) = crate::git::entries(root)?;
        let untracked: HashSet<PathBuf> = untracked.into_iter().collect();
        let mut listing: Vec<PathBuf> = entries.iter().map(|e| e.rel.clone()).collect();
        // A symlink or a gitlink is not a document: the walk reads through neither, and
        // `tree` names each as what it is.
        let files: Vec<PathBuf> = entries
            .iter()
            .filter(|e| e.kind == crate::git::EntryKind::File)
            .map(|e| e.rel.clone())
            .collect();
        let links: Vec<crate::git::Entry> = entries
            .into_iter()
            .filter(|e| e.kind != crate::git::EntryKind::File)
            .collect();
        // A generated file and an installed one are outside the walk by construction: the
        // first is a function of the tree, the second is judged by its bytes alone.
        let changelog_crates =
            crate::changelogs::changelog_crates(manifest, &files, &|rel: &Path| {
                std::fs::read_to_string(root.join(rel))
            });
        let mut generated = crate::index::generated_paths(manifest, &changelog_crates, &listing);
        let retired = crate::index::register_index_paths(manifest, &listing);
        // Git continues to list an unstaged deletion. A retired listing is
        // never a source document, and migration removes it without staging.
        // Keep missing authored files visible to the unreadable-file check.
        listing.retain(|rel| {
            !retired.contains(rel)
                || !root
                    .join(rel)
                    .symlink_metadata()
                    .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        });
        generated.extend(retired);
        generated.extend(crate::entity::Anchors::of(manifest, &listing).subject_material(&listing));
        generated.extend(files.iter().filter(|f| manifest.owned(f)).cloned());
        // A plan's material leaves the walk by construction and is read for nothing; the
        // listing still holds it, so a link into it resolves.
        generated.extend(
            files
                .iter()
                .filter(|f| plan_material(manifest, f) || historical_excerpt(f))
                .cloned(),
        );
        for path in walk::live_files(root, walk_config, &files, &generated) {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            let text = match std::fs::read_to_string(&path) {
                Ok(t) => t,
                // **Not silence.** A file the walk cannot read leaves the model AND the
                // inverse assertion, so a citation in it is checked by nothing and the run
                // still passes. One byte of Windows-1252 — a pasted em dash — does it. The
                // document is kept, empty, carrying the reason, so a check reports it.
                Err(e) => {
                    // A path git lists and the working tree does not hold is a tracked file
                    // deleted and not yet staged. It stays in the walk and is reported, rather
                    // than being dropped: dropping it would take a live document out of every
                    // check on the strength of a working-tree state, and the whole point of
                    // reading the listing from git is that nothing does that silently.
                    docs.push(Document::unreadable(rel, unread(&e)));
                    continue;
                }
            };
            docs.push(Document::scanned(rel, text, &checker));
        }
        let installed = files
            .iter()
            .filter(|f| manifest.owned(f) && f.extension().is_some_and(|e| e == "md"))
            .filter_map(|rel| {
                let text = std::fs::read_to_string(root.join(rel)).ok()?;
                Some((rel.clone(), text))
            })
            .collect();
        let mut model = Self {
            root: root.to_path_buf(),
            docs,
            listing,
            links,
            untracked,
            checker_sources,
            installed: Vec::new(),
            changelog_crates: Default::default(),
        };
        model.changelog_crates = changelog_crates;
        model.set_installed(installed);
        Ok(model)
    }

    /// Git's live listing of the project, project-relative, before any manifest exclusion.
    ///
    /// What the survey answers "does this path exist" out of. Empty for a model assembled in
    /// memory, which has no tree behind it.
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

    /// How many walked Rust files sit under the checker's own directory, their literals read
    /// as data.
    ///
    /// Zero in a checkout that holds the tool is the loud failure of
    /// `design@check@checker-directories-are-compiled-in`: the compiled path and the walked tree
    /// disagree, and the tool's fixtures are being read as citations.
    pub fn checker_files(&self) -> usize {
        self.docs
            .iter()
            .filter(|d| d.literals == Literals::Data)
            .count()
    }

    /// A model assembled from text rather than from a checkout, for a test.
    ///
    /// It takes no walk configuration: what the walk skips decides which files exist, and a
    /// caller handing the text in has already decided that. It holds no changelog crates, whatever
    /// a manifest declares, so nothing is assembled over it and the changelog checks judge nothing,
    /// until the caller sets them with [`Model::set_changelog_crates`].
    pub fn from_documents(docs: Vec<(PathBuf, String)>) -> Self {
        Self::from_documents_under(docs, &[])
    }

    /// The same, with the checker's own directory named as a PROJECT-RELATIVE path.
    ///
    /// `build` takes an absolute directory and canonicalises it against the checkout; there is
    /// no checkout here, so the caller states the directory the way every document in the list
    /// is stated. A Rust file under it reads its string literals as data, per
    /// `design@check@checker-source-literals-are-data`. `commits` needs this because a per-commit
    /// model is assembled from git objects and would otherwise read the tool's own fixtures as
    /// live citations at every commit in the range. It holds no changelog crates, as
    /// [`Model::from_documents`] holds none.
    pub fn from_documents_under(docs: Vec<(PathBuf, String)>, checker: &[&Path]) -> Self {
        let docs = docs
            .into_iter()
            .filter(|(rel, _)| !historical_excerpt(rel))
            .filter(|(rel, _)| !crate::plan::place(rel).is_some_and(|p| p.material))
            .map(|(rel, text)| Document::scanned(rel, text, checker))
            .collect();
        Self {
            root: PathBuf::new(),
            docs,
            listing: Vec::new(),
            links: Vec::new(),
            untracked: HashSet::new(),
            checker_sources: checker.iter().map(|p| p.to_path_buf()).collect(),
            installed: Vec::new(),
            changelog_crates: Default::default(),
        }
    }

    /// The changelog crates of the tree the model was built from, and what kept a Component's
    /// `Cargo.toml` from being read.
    pub fn changelog_crates(&self) -> &crate::changelogs::Crates {
        &self.changelog_crates
    }

    /// Set the changelog crates of a model assembled from a tree's text rather than built from a
    /// checkout, as [`changelog_crates`](crate::changelogs::changelog_crates) reads them from that tree before its walk.
    pub fn set_changelog_crates(&mut self, crates: crate::changelogs::Crates) {
        self.changelog_crates = crates;
    }

    /// Set the installed copies the model holds, each project-relative with its text.
    ///
    /// `build` reads them off the disk; `commits` hands in a commit's own blobs, so each commit's
    /// entities are its own installed set's. A copy is markdown, so it is parsed with no literal
    /// mode, and nothing walks it.
    pub fn set_installed(&mut self, copies: Vec<(PathBuf, String)>) {
        self.installed = parsed_prose(copies);
    }

    /// The installed copies, parsed: read by the entity table for definitions, and for references
    /// only by the findings of `[walk.citation-free] entries`, where a glob of it matches a copy.
    pub fn installed(&self) -> &[Document] {
        &self.installed
    }

    /// Add a document the caller could not read, empty and carrying the reason.
    ///
    /// The way `build` keeps an unreadable file: in the model, so that `tree` reports
    /// it and the run stops there, rather than absent, which is the silence the walk exists
    /// against. `commits` uses it for a tree entry that git's object store does not hold, as
    /// [`Trouble::NoBlob`], and for one whose bytes are not UTF-8, as [`Trouble::NotUtf8`], the
    /// cause `build` gives such a file in the working tree, so a commit's blob and a checkout's
    /// file are told one repair. `trouble` is the cause of the finding `tree` reports.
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

    /// Every observation as one sorted line: `path<TAB>line<TAB>kind<TAB>value`.
    ///
    /// This exists to be compared against another implementation of the same walk and scan,
    /// over the whole tree at once rather than over a sample.
    #[cfg(test)]
    pub(crate) fn canonical(&self) -> String {
        self.canonical_with(&[])
    }

    /// The same, with each extension's rows merged in: per document and line, an extension's
    /// rows before `check`'s, as one scanner emitting both would order them.
    pub fn canonical_with(&self, extra: &[DumpRow]) -> String {
        // (document, line, source, order) sorts every row; the source puts an extension's
        // row first on a shared line, and the order keeps each source's own sequence.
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

/// Why a walked file could not be read off the working tree, and the repair of that cause.
///
/// Each cause needs its own repair, per `design@check@finding-names-the-repair`. A path git lists
/// and the working tree does not hold is a tracked file deleted and not yet staged; one the working
/// tree holds as a directory is a tracked file replaced by one, which is moved aside; bytes that
/// are not UTF-8 are re-encoded or kept out of the walk; any other refusal, such as a permission,
/// is the reading user's to lift.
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

/// `(kind, value)` for the canonical dump. An empty kind is left out of it.
fn describe(what: &Observation) -> (&'static str, String) {
    match what {
        Observation::Heading { level, text } => ("heading", format!("{level} {text}")),
        // The site rides along, so the dump says where a slug sat; whether that site defines
        // is the entity table's decision, which depends on the register's level.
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
        // As written, and `beside-issue` after it where its paragraph holds a reference to an
        // issue entry, so a dumped row tells why the lint left it silent.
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
        // Left out: every one-word code span is a bare name and every hyphenated word a plain
        // word, so the dump would list most of the prose, and either observation matters only
        // where the entity table defines its id, which the lints on ids judge.
        Observation::BareName(_) | Observation::PlainWord(_) => ("", String::new()),
    }
}

#[cfg(test)]
mod project;

#[cfg(test)]
mod tests {
    use super::project::Project;
    use super::*;

    /// Two Components define the same local id and cite each other. The checkout, index and
    /// in-memory model must agree on definition sites and links. The checker fixture is data,
    /// while the same literal in a sibling crate supplies a second inbound site.
    ///
    /// Mutations caught: in `Inbound::build` of `path@model@src/records.rs`,
    /// `.entry((kind, anchor.to_string(), id.to_string()))` made
    /// `.entry((kind, String::new(), id.to_string()))` loses the anchor. In `Model::build`,
    /// `Document::scanned(rel, text, &checker)` made `Document::scanned(rel, text, &[])`
    /// makes a checker fixture a live citation only in the disk model.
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
        // Change just the checkout after staging. An accidental live read in the
        // snapshot path would lose the right-to-left edge.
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

    /// The claim: an extension's row of the dump names the document the extension gave, spelled with
    /// `/`. Mutation checked, in `canonical_with`: `self.docs[row.doc]` made `self.docs[0]`; caught.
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

    /// The claim: of a project's files, every file under a plan's `material/` is material, whatever
    /// its extension, and no authored document of a plan, nested or not, nor a `material/`
    /// outside a plan.
    #[test]
    fn a_plan_s_material_is_every_file_under_its_material_directory_alone() {
        let manifest = Manifest::parse(
            Path::new("/nowhere"),
            "[project]\nhandbook = 'v1'\nchecker-version = \"fixture\"\nname = \"tiny\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n[agents]\nharness = []\n",
        )
        .expect("declared");
        let p = "docs/plans/a-plan";
        for (rel, material) in [
            (format!("{p}/material/notes.md"), true),
            (format!("{p}/material/transcripts/1.txt"), true),
            (format!("{p}/material/previous/old-plan/README.md"), true),
            (format!("{p}/material/image.png"), true),
            (format!("{p}/README.md"), false),
            (format!("{p}/design.md"), false),
            (format!("{p}/a-step/README.md"), false),
            ("docs/plans/index.md".to_string(), false),
            ("docs/design/material/notes.md".to_string(), false),
            ("material/notes.md".to_string(), false),
        ] {
            assert_eq!(plan_material(&manifest, Path::new(&rel)), material, "{rel}");
        }
    }

    /// The claim: a walked file the working tree will not give as text is told its own cause, each
    /// cause a [`Trouble`] of its own, so each names its own repair: a deletion not staged, a
    /// directory in its place, bytes that are not UTF-8, and any other refusal; and no cause's
    /// statement names a repair, since the repair is its second text. Mutation checked: each arm of
    /// `unread` folded into the last.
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

    // Every fixture is written as the bytes it means: the checker reads no string literal of
    // its own source, per `design@check@checker-source-literals-are-data`.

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

    /// A dumped reference reads back as the text it was written as.
    ///
    /// The dump is what a person greps the tree with, so a row whose value cannot be found in
    /// the file the row names is worse than no row: it reports a reference that appears
    /// nowhere. Concatenating two halves in the wrong order once produced exactly that, on
    /// every qualified reference in the repository at once, and nothing here read the value.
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
        // The property the row exists for, asserted rather than assumed: the value is a
        // substring of the line it was read from.
        assert!(written.contains(value), "the value greps in its source");
    }

    /// A span parsing as no reference keeps its raw text and is a different kind. A span with a
    /// hash sign and a bare `R` and digits are no observation at all.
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
        // Markdown carries it directly, a doc comment's content is markdown and carries it
        // too, and a string literal bound to a name is data whatever it spells.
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

    /// The claim: a stated checker directory reads the Rust literals under it as data, and
    /// leaves every other file's alone.
    ///
    /// `commits` assembles a model per commit out of git objects, so it cannot canonicalise a
    /// compiled path against a checkout the way `build` does. Without the directory the tool's
    /// own fixtures are read as live citations at every commit in the range, and every commit
    /// is then reported as a tree that fails.
    #[test]
    fn a_stated_checker_directory_reads_its_rust_literals_as_data() {
        // Unbound on purpose: a literal BOUND to a name is data in either mode, per
        // `design@model@grammars-not-prefixes`, so a fixture written that way would pass
        // whichever mode the model chose.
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

        // Told nothing, every literal is prose — which is what `from_documents` gives.
        let untold = Model::from_documents(docs);
        assert!(
            untold.canonical().contains("tools/knowledge/src/a.rs"),
            "{}",
            untold.canonical()
        );
        assert_eq!(untold.checker_files(), 0);
    }

    /// The claim: every stated checker directory exempts the Rust literals under it, since the
    /// tool's source spans one Component per library a binary is built from.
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
        // There are no longer two views of a file to keep in step. There is the file, and
        // the prose pulled out of it, and every line of that prose says where it came from —
        // which is what a finding's line number is built out of.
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
