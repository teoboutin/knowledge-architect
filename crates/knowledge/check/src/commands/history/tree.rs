//! Read a commit's tree, or the tree Git's index would commit, from Git objects and judge it.
//!
//! `commits` judges each message against a tree assembled here. `check --staged` and `generate
//! --staged` work on the index, per `design@check@staged-tree-source`. The one list of generated
//! files that every writer uses is here too, per `design@check@one-list-of-generated-files`.

use crate::commands::outcome::{IndexOutcome, IndexState, Judgement};
use crate::model::changelog::Refused;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::finding::{GitRead, Link, Unloadable};
use crate::check::{self, Inputs};
use crate::extension::{Extension, Prepared, Purpose, Snapshot, Tree};
use crate::git::{ObjectId, Source};
use crate::model::document::Trouble;
use crate::model::listing::Survey;
use crate::model::table::Anchors;
use crate::model::{slashed, MANIFEST_NAME};
use crate::{Finding, Manifest, Model};

/// One tree, with what the checks and a commit message are judged against.
pub(super) struct Assembly {
    pub(super) manifest: Manifest,
    pub(super) model: Model,
    /// Each prepared extension with its check names. Filled at [`Depth::Judged`] alone.
    pub(super) prepared: Vec<(&'static [&'static str], Box<dyn Prepared>)>,
    pub(super) committed: HashMap<PathBuf, String>,
    pub(super) configs: HashMap<PathBuf, String>,
    /// The `register.toml` files whose bytes are not UTF-8.
    pub(super) configs_not_text: HashSet<PathBuf>,
    /// The generated files whose blobs are not UTF-8.
    pub(super) generated_unreadable: HashSet<PathBuf>,
    pub(super) survey: Survey,
    pub(super) ignored: HashSet<String>,
    pub(super) tracked_and_ignored: Vec<PathBuf>,
    pub(super) worktrees_ignored: bool,
    /// Whether the ignore rules of the working tree cover the private instruction file and none of
    /// the handbook's files that have to be committed. `None` for a project with neither.
    pub(super) local_document_ignored: Option<bool>,
    /// Whether this is a commit that holds the private instruction file that Claude read up to
    /// version 0.12.0.
    pub(super) local_document_committed: bool,
    /// What is wrong with the tree: the findings of every check at [`Depth::Judged`], those of
    /// phases 1 to 3 at [`Depth::Gated`] and nothing at [`Depth::References`].
    pub(super) trouble: Vec<Finding>,
    /// The phase that stopped the run, if one did. The model is then incomplete. Do not judge the
    /// commit's own message against it. Unless phase 1 stopped, the next commit can still use the
    /// tree as its parent.
    pub(super) stopped: Option<check::Phase>,
    /// Whether the handbook must be the current edition. True for the index alone, per
    /// `design@check@only-check-compares-installed-files`.
    pub(super) compare_entry: bool,
    /// The report that `check` would print. `None` at [`Depth::References`], and at
    /// [`Depth::Gated`] when nothing stopped the run.
    pub(super) report: Option<check::Report>,
    /// Kept for a writer, which prepares the extensions over it. `None` at [`Depth::References`]
    /// and after a stop.
    pub(super) snapshot: Option<Snapshot>,
}

impl Assembly {
    pub(super) fn anchors(&self) -> Anchors {
        Anchors::of(&self.manifest, &self.survey.present)
    }

    pub(super) fn inputs(&self) -> Inputs<'_> {
        Inputs {
            committed: &self.committed,
            configs: &self.configs,
            configs_not_text: &self.configs_not_text,
            generated_unreadable: &self.generated_unreadable,
            present: &self.survey.present,
            directories: &self.survey.directories,
            outside: &self.survey.outside,
            ignored: &self.ignored,
            tracked_and_ignored: &self.tracked_and_ignored,
            refused: &self.survey.refused,
            links: &self.survey.links,
            worktrees_ignored: self.worktrees_ignored,
            local_document_ignored: self.local_document_ignored,
            local_document_committed: self.local_document_committed,
            compare_entry: self.compare_entry,
        }
    }
}

const STAGE_REPAIR: &str = "repair what the reason names, and run again";

impl Unloadable {
    /// The error of a command that cannot run over this tree. The second line is indented to stand
    /// under the `error: ` that the caller prints.
    fn refusal(&self, lead: &str, judged: check::Judged) -> String {
        format!("{lead}: {}\n       {}", self.why(), self.repair(judged))
    }
}

/// The same for a refusal to generate the files.
fn generated_refusal(lead: &str, refused: Refused) -> String {
    format!("{lead}: {}\n       {}", refused.why, refused.repair)
}

/// What was read from one tree, before any check.
struct FromTree {
    manifest: Manifest,
    /// Every path of the tree, links and submodules included.
    listing: Vec<PathBuf>,
    /// The same paths, each with the id of its content.
    oids: std::collections::BTreeMap<PathBuf, String>,
    /// The links and submodules, which are not read as documents.
    links: Vec<crate::git::Entry>,
    blobs: std::collections::BTreeMap<PathBuf, String>,
    /// The files read whose bytes are not UTF-8, for the survey. One that the walk covers is still
    /// a document, without text.
    not_text: std::collections::BTreeMap<PathBuf, crate::model::listing::Outside>,
}

/// Read the manifest of one tree, configure the extensions against it, and read every file that a
/// check may need.
///
/// Files that no check reads are left alone, since this runs for each commit of a range and a
/// project can hold megabytes of them. If phase 1 has a complaint about the manifest, nothing more
/// is read.
fn read_tree(
    root: &Path,
    source: Source,
    generated_extra: &[PathBuf],
    extensions: &mut [Box<dyn Extension>],
) -> Result<FromTree, Unloadable> {
    // Ask this before listing. The listing would fail on the same paths and name only the first.
    if source == Source::Index {
        let unmerged =
            crate::git::unmerged(root).map_err(|e| Unloadable::git(GitRead::UnmergedPaths, e))?;
        if !unmerged.is_empty() {
            return Err(Unloadable::Unmerged { paths: unmerged });
        }
    }
    let listed = crate::git::snapshot_entries(root, source)
        .map_err(|e| Unloadable::git(GitRead::Listing, e))?;
    let oids = oids_by_path(&listed);
    let entries: Vec<crate::git::Entry> = listed
        .iter()
        .map(crate::git::SnapshotEntry::entry)
        .collect();
    let listing: Vec<PathBuf> = entries.iter().map(|e| e.rel.clone()).collect();
    let links: Vec<crate::git::Entry> = entries
        .iter()
        .filter(|e| e.kind != crate::git::EntryKind::File)
        .cloned()
        .collect();
    let files: Vec<PathBuf> = entries
        .into_iter()
        .filter(|e| e.kind == crate::git::EntryKind::File)
        .map(|e| e.rel)
        .collect();
    let manifest_rel = PathBuf::from(MANIFEST_NAME);
    // Keep this apart from an absent manifest. `check` follows the link on disk, so the advice to
    // stage the file would make no sense to the reader.
    if let Some(link) = links.iter().find(|e| e.rel == manifest_rel) {
        let link = match link.kind {
            crate::git::EntryKind::Gitlink => Link::Submodule,
            _ => Link::Symbolic,
        };
        return Err(Unloadable::ManifestLinked { link });
    }
    // Look in the listing first. For a file announced with `git add -N`, Git would hand over an
    // empty blob, and the project would seem to have an empty manifest.
    if !files.contains(&manifest_rel) {
        return Err(Unloadable::ManifestAbsent);
    }
    let declaration = crate::git::blobs(root, source, std::slice::from_ref(&manifest_rel))
        .map_err(|e| Unloadable::git(GitRead::Manifest, e))?;
    let Some(text) = declaration.get(&manifest_rel) else {
        return Err(Unloadable::ManifestAbsent);
    };
    let mut manifest =
        Manifest::parse(root, text).map_err(|reason| Unloadable::ManifestRefused { reason })?;
    // Do this before the walk. The extensions name the files they generate here, and those are no
    // documents.
    crate::extension::configure(&mut manifest, extensions);
    if !manifest.complaints().is_empty() {
        return Ok(FromTree {
            manifest,
            listing,
            oids,
            links,
            blobs: Default::default(),
            not_text: Default::default(),
        });
    }
    let walk = manifest.walk();
    let mut wanted: Vec<PathBuf> = files
        .iter()
        .filter(|rel| !crate::model::listing::skipped(rel, walk) && !walk.skip_files.contains(rel))
        .cloned()
        .collect();
    for rel in generated_extra {
        if listing.contains(rel) {
            wanted.push(rel.clone());
        }
    }
    // The definitions that old versions installed are read even where the walk excludes them.
    wanted.extend(
        files
            .iter()
            .filter(|rel| manifest.owned(rel) && rel.extension().is_some_and(|e| e == "md"))
            .cloned(),
    );
    // The material of a plan is among these files though it defines nothing. The survey needs it to
    // answer links into it.
    wanted.sort();
    wanted.dedup();
    let mut blobs = std::collections::BTreeMap::new();
    let mut not_text = std::collections::BTreeMap::new();
    for (rel, bytes) in crate::git::blob_bytes(root, source, &wanted)
        .map_err(|e| Unloadable::git(GitRead::Blobs, e))?
    {
        match String::from_utf8(bytes) {
            Ok(text) => {
                blobs.insert(rel, text);
            }
            Err(e) => {
                not_text.insert(
                    rel,
                    crate::model::listing::Outside::from_bytes(e.as_bytes()),
                );
            }
        }
    }
    Ok(FromTree {
        manifest,
        listing,
        oids,
        links,
        blobs,
        not_text,
    })
}

/// The id of each file's content, as a [`Snapshot`] takes them.
fn oids_by_path(
    listed: &[crate::git::SnapshotEntry],
) -> std::collections::BTreeMap<PathBuf, String> {
    listed
        .iter()
        .map(|e| (e.entry().rel, e.oid().to_string()))
        .collect()
}

/// How much of a tree the caller needs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Depth {
    /// Only what resolving a citation needs, for a parent that was not judged itself. This runs no
    /// check and prepares no extension, which saves most of the time.
    References,
    /// Every check of `check` and of each extension.
    Judged,
    /// Phases 1 to 3, which every writer requires. The writer prepares the extensions itself.
    Gated,
}

/// Load one tree, and judge it as far as `depth` asks.
///
/// This leaves `extensions` configured against the manifest of this tree, whatever they were
/// configured against before.
///
/// The index is judged by the same rules as a clean checkout of it. A commit is held to fewer,
/// since it cannot be expected to hold today's handbook. An extension learns which from `purpose`,
/// per `design@check@extension-leaves-out-checks-not-about-the-tree`.
pub(super) fn commit_tree(
    root: &Path,
    source: Source,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
    depth: Depth,
    purpose: Purpose,
) -> Result<Assembly, Unloadable> {
    let read = read_tree(root, source, &[], extensions)?;
    let judging = matches!(depth, Depth::Judged | Depth::Gated);
    let manifest = read.manifest;
    if !manifest.complaints().is_empty() {
        // Nothing was read, so the caller must not use this tree as a parent either, per
        // `design@check@message-references-resolve-in-either-tree`.
        let model = Model::from_documents(Vec::new());
        let survey = crate::model::listing::from_listing(&manifest, &model, &[], &[], |_| {
            crate::model::listing::Outside::Missing
        });
        let trouble = if judging {
            manifest.complaints().to_vec()
        } else {
            Vec::new()
        };
        let report = judging.then(|| {
            check::Report::stopped(
                check::Stop {
                    phase: check::Phase::Resolution,
                    findings: trouble.clone(),
                },
                &model,
            )
        });
        return Ok(Assembly {
            manifest,
            model,
            prepared: Vec::new(),
            committed: HashMap::new(),
            configs: HashMap::new(),
            configs_not_text: HashSet::new(),
            generated_unreadable: HashSet::new(),
            survey,
            ignored: HashSet::new(),
            tracked_and_ignored: Vec::new(),
            worktrees_ignored: true,
            local_document_ignored: None,
            local_document_committed: false,
            trouble: trouble.into_iter().map(Finding::from).collect(),
            stopped: Some(check::Phase::Resolution),
            compare_entry: false,
            report,
            snapshot: None,
        });
    }
    // Take the anchors from this tree's own listing. The working tree may hold other plans.
    let anchors = Anchors::of(&manifest, &read.listing);
    let files: Vec<PathBuf> = read
        .listing
        .iter()
        .filter(|rel| !read.links.iter().any(|e| e.rel == **rel))
        .cloned()
        .collect();
    // `Model::build` finds the changelog crates the same way on disk. A linked `Cargo.toml` counts
    // in neither. The two errors stand for a file that is not text and one that is not there.
    let changelog_crates =
        crate::model::changelog::changelog_crates(&manifest, &files, &|rel: &Path| match read
            .blobs
            .get(rel)
        {
            Some(text) => Ok(text.clone()),
            None if read.not_text.contains_key(rel) => Err(std::io::ErrorKind::InvalidData.into()),
            None => Err(std::io::ErrorKind::NotFound.into()),
        });
    let generated =
        crate::model::generated::generated_paths(&manifest, &changelog_crates, &read.listing);
    // Files that old versions installed are outside the walk, per
    // `design@check@installed-files-outside-the-walk`. Their text is still used below to resolve
    // citations.
    let installed: Vec<PathBuf> = files
        .iter()
        .filter(|f| manifest.owned(f))
        .cloned()
        .collect();
    // `Model::build` leaves out the same groups of files. Change both lists together, or `check`
    // and `commits` read different documents. The survey keeps these files, so links to them
    // resolve.
    let mut excluded = generated.clone();
    excluded.extend(crate::model::generated::register_index_paths(
        &manifest,
        &read.listing,
    ));
    excluded.extend(installed.iter().cloned());
    excluded.extend(anchors.subject_material(&read.listing));
    excluded.extend(
        files
            .iter()
            .filter(|f| {
                crate::model::listing::work_material(f)
                    || crate::model::listing::historical_excerpt(f)
            })
            .cloned(),
    );
    let walked =
        crate::model::listing::live_files(Path::new(""), manifest.walk(), &files, &excluded);
    let mut blobs = read.blobs;
    // The walk reads neither the generated files nor the options of the registers. The checks do.
    let mut extra: Vec<PathBuf> = generated.iter().cloned().collect();
    for (_, _, home) in anchors.instances() {
        extra.push(home.config.clone());
    }
    let mut not_text = read.not_text;
    extra.retain(|rel| {
        read.listing.contains(rel) && !blobs.contains_key(rel) && !not_text.contains_key(rel)
    });
    // Tell a file that is not UTF-8 from an absent one. Options read as absent would silently
    // declare no group.
    for (rel, bytes) in crate::git::blob_bytes(root, source, &extra)
        .map_err(|e| Unloadable::git(GitRead::GeneratedFiles, e))?
    {
        match String::from_utf8(bytes) {
            Ok(text) => {
                blobs.insert(rel, text);
            }
            Err(e) => {
                not_text.insert(
                    rel,
                    crate::model::listing::Outside::from_bytes(e.as_bytes()),
                );
            }
        }
    }

    let mut docs = Vec::new();
    let mut missing = Vec::new();
    for rel in &walked {
        match blobs.get(rel) {
            Some(text) => docs.push((rel.clone(), text.clone())),
            // Keep a file without text as an unreadable document, so that it is reported. Leaving
            // it out would hide it from every check.
            None => missing.push(rel.clone()),
        }
    }
    let mut model = Model::from_documents_under(docs, checker);
    model.set_changelog_crates(changelog_crates);
    // Use the definitions installed in this tree, and not those on disk.
    model.set_installed(
        installed
            .iter()
            .filter(|rel| rel.extension().is_some_and(|e| e == "md"))
            .filter_map(|rel| blobs.get(rel).map(|text| (rel.clone(), text.clone())))
            .collect(),
    );
    // The first needs the file repaired and the second the repository, per
    // `design@check@finding-names-the-repair`.
    for rel in missing {
        if not_text.contains_key(&rel) {
            model.push_unreadable(rel, Trouble::NotUtf8);
        } else {
            model.push_unreadable(rel, Trouble::NoBlob);
        }
    }

    let mut committed = HashMap::new();
    let mut generated_unreadable = HashSet::new();
    for rel in extra_generated(&generated) {
        if let Some(text) = blobs.get(&rel) {
            committed.insert(rel, text.clone());
        } else if not_text.contains_key(&rel) {
            generated_unreadable.insert(rel);
        }
    }
    let mut configs = HashMap::new();
    let mut configs_not_text = HashSet::new();
    for (_, _, home) in anchors.instances() {
        if let Some(text) = blobs.get(&home.config) {
            configs.insert(home.config.clone(), text.clone());
        } else if not_text.contains_key(&home.config) {
            configs_not_text.insert(home.config.clone());
        }
    }
    let survey =
        crate::model::listing::from_listing(&manifest, &model, &read.listing, &read.links, |rel| {
            match blobs.get(rel) {
                // A NUL byte is valid UTF-8, so a file that decoded can still be binary.
                Some(text) => crate::model::listing::Outside::from_bytes(text.as_bytes()),
                None if crate::model::handbook::classify(&manifest, rel)
                    == Some(crate::model::handbook::Kind::Input) =>
                {
                    crate::model::listing::Outside::Unreadable(
                        "project guidance requires UTF-8".into(),
                    )
                }
                None => not_text.get(rel).cloned().unwrap_or_else(|| {
                    crate::model::listing::Outside::Unreadable(Trouble::NoBlob.texts().0)
                }),
            }
        });
    // This and the next two questions are answered by the `.gitignore` files on disk, whatever tree
    // is judged, since Git cannot ask them of a commit. A changed rule can then cause a finding in
    // an old commit or hide one. See `design@check@a-commit-message-is-a-document`.
    let queries = crate::model::resolve::ignore_queries(&model, &anchors);
    let ignored = crate::git::ignored_by_exact_case(root, &queries).map_err(|e| {
        Unloadable::IgnoreUnasked {
            reason: e.to_string(),
        }
    })?;
    let worktrees_ignored = crate::model::foundation::worktrees_ignored(&manifest)
        .map_err(|e| Unloadable::git(GitRead::WorktreesIgnored, e))?;
    let local_document_ignored = crate::model::foundation::local_document_ignored(&manifest)
        .map_err(|e| Unloadable::git(GitRead::LocalDocumentIgnored, e))?;
    // In the working tree and the index, a tracked file that the rules cover is found as tracked
    // and ignored. A commit has no index to ask, so look for the file itself.
    let local_document_committed = matches!(source, Source::Commit(_))
        && manifest.installed_suite()
        && read
            .listing
            .contains(&PathBuf::from(crate::model::declared::LOCAL_AGENT_DOCUMENT));
    let staged = source == Source::Index;
    let tracked_and_ignored = if staged {
        crate::git::tracked_and_ignored(root)
            .map_err(|e| Unloadable::git(GitRead::TrackedAndIgnored, e))?
    } else {
        Vec::new()
    };

    let mut assembly = Assembly {
        manifest,
        model,
        prepared: Vec::new(),
        committed,
        configs,
        configs_not_text,
        generated_unreadable,
        survey,
        ignored,
        tracked_and_ignored,
        worktrees_ignored,
        local_document_ignored,
        local_document_committed,
        trouble: Vec::new(),
        stopped: None,
        compare_entry: staged,
        report: None,
        snapshot: None,
    };
    if !judging {
        return Ok(assembly);
    }
    let report = match check::foundation(&assembly.model, &assembly.manifest, &assembly.inputs()) {
        Err(stop) => {
            assembly.stopped = Some(stop.phase);
            check::Report::stopped(stop, &assembly.model)
        }
        Ok(()) if depth == Depth::Gated => {
            assembly.snapshot = Some(Snapshot::new(root, source, read.oids, blobs));
            return Ok(assembly);
        }
        Ok(()) => {
            // Prepare only now. It can be slow, and a tree that stopped needs none of it.
            let snapshot = Snapshot::new(root, source, read.oids, blobs);
            for extension in extensions.iter_mut() {
                let prepared = extension
                    .prepare(
                        &assembly.manifest,
                        &assembly.model,
                        Tree::Snapshot(&snapshot),
                        purpose,
                    )
                    .map_err(|reason| Unloadable::ExtensionUnprepared { reason })?;
                assembly.prepared.push((extension.checks(), prepared));
            }
            assembly.snapshot = Some(snapshot);
            let with: Vec<(&[&'static str], &dyn Prepared)> = assembly
                .prepared
                .iter()
                .map(|(c, p)| (*c, p.as_ref()))
                .collect();
            check::run_with(
                &assembly.model,
                &assembly.manifest,
                &assembly.inputs(),
                &with,
            )
        }
    };
    assembly.trouble = report.findings.clone();
    assembly.report = Some(report);
    Ok(assembly)
}

/// `check --staged`: every check, over the tree Git's index would commit.
///
/// If that tree cannot be loaded, as during a conflicted merge, the command could not run.
pub(in crate::commands) fn check_staged(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Judgement, String> {
    let root = manifest.root();
    let (inside, named) = crate::model::listing::snapshot_checker_dirs(root, checker)
        .map_err(|e| format!("cannot read the project root: {e}"))?;
    let inside: Vec<&Path> = inside.iter().map(PathBuf::as_path).collect();
    let assembly = commit_tree(
        root,
        Source::Index,
        &inside,
        extensions,
        Depth::Judged,
        Purpose::Check,
    )
    .map_err(|e| e.refusal("the staged tree cannot be judged", check::Judged::Index))?;
    let mut report = assembly
        .report
        .expect("a tree assembled at `Depth::Judged` carries its report");
    report.structure.checker_sources = named;
    // Someone who forgot to stage would otherwise take the pass for a verdict on their edits.
    let tree = if crate::git::index_differs_from_head(root).map_err(|e| e.to_string())? {
        "staged"
    } else {
        "staged (nothing staged: the tree of HEAD)"
    };
    Ok(crate::commands::judgement(
        report,
        &assembly.model,
        Some(tree),
        crate::model::RenderContext {
            command: manifest.command().to_string(),
            judged: crate::model::Judged::Index,
        },
    ))
}

/// `generate --staged`: write into the index the generated files that the staged tree needs, and
/// leave the working tree alone.
///
/// An `Err` promises that the index is as it was. Everything that can refuse comes before the one
/// locked write, per `design@check@index-staged-write`.
pub(in crate::commands) fn index_staged(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<IndexOutcome, String> {
    let root = manifest.root();
    let (inside, _) = crate::model::listing::snapshot_checker_dirs(root, checker)
        .map_err(|e| format!("cannot read the project root: {e}"))?;
    let inside: Vec<&Path> = inside.iter().map(PathBuf::as_path).collect();
    let assembly = commit_tree(
        root,
        Source::Index,
        &inside,
        extensions,
        Depth::Gated,
        Purpose::Index,
    )
    .map_err(|e| e.refusal("the staged tree cannot be read", check::Judged::Index))?;
    if let Some(report) = assembly
        .report
        .as_ref()
        .filter(|_| assembly.stopped.is_some())
    {
        return Err(format!(
            "the staged model is incomplete: {}. `{} check --staged` reports them. Nothing \
             was written.",
            report.phase.stop_line(report.findings.len()),
            manifest.command()
        ));
    }
    let snapshot = assembly
        .snapshot
        .as_ref()
        .expect("a gated tree that passed the gate keeps its snapshot");
    let generated = generated_list(
        &assembly.manifest,
        &assembly.model,
        &assembly.inputs(),
        Tree::Snapshot(snapshot),
        extensions,
    )
    .map_err(|r| generated_refusal("the staged tree's generated files cannot be computed", r))?;
    // A path that the index holds as a link or a submodule needs no refusal here. Phase 2 reported
    // it, or a row of `[walk]` keeps it and `git::stage_edition` refuses it.
    for (rel, _) in &generated {
        let dir = rel.parent().unwrap_or(Path::new(""));
        if !dir.as_os_str().is_empty()
            && !assembly.survey.directories.contains(dir)
            && !crate::commands::apply::owned(&assembly.manifest, rel)
        {
            return Err(format!(
                "{}: the directory this file is generated into is not in the staged tree. \
                 Nothing was written.\n       stage a file under that directory, or give the \
                 file a path in a directory the staged tree holds: by the configuration of the \
                 extension that generates it, or by `[changelog] assembled` for the assembled \
                 changelog",
                slashed(dir)
            ));
        }
    }
    // Git would accept any of the files, and the next check would stop because it is both tracked
    // and ignored.
    crate::commands::refuse_ignored(root, generated.iter().map(|(rel, _)| rel.as_path()))
        .map_err(|(what, repair)| format!("{what} Nothing was written.\n       {repair}"))?;
    let mut outcome = IndexOutcome {
        files: Vec::new(),
        out_of_date: Vec::new(),
        long_instructions: check::long_instructions(
            &assembly.manifest,
            generated.iter().map(|(rel, text)| (rel, text)),
        ),
        command: manifest.command().to_string(),
        failure: None,
    };
    let mut stale = Vec::new();
    let listed =
        crate::commands::apply::Listed::new(&assembly.manifest, &assembly.inputs(), &generated);
    stale.extend(
        listed
            .retired
            .iter()
            .map(|rel| crate::model::Fix::Remove { path: rel.clone() }),
    );
    for (rel, text) in generated {
        if assembly.committed.get(&rel) == Some(&text) {
            outcome.files.push((rel, IndexState::Current));
        } else {
            stale.push(crate::model::Fix::Write { path: rel, text });
        }
    }
    let fixes: Vec<&crate::model::Fix> = stale.iter().collect();
    let applied = crate::commands::apply::apply(
        root,
        &fixes,
        &listed,
        crate::commands::apply::Destination::Index,
    )?;
    // Nothing was staged. The reason names the cause and may end with a period of its own.
    if let Some(e) = applied.failure {
        outcome.failure = Some(format!(
            "{}. Nothing was staged.\n       {STAGE_REPAIR}",
            e.trim_end().trim_end_matches('.')
        ));
        return Ok(outcome);
    }
    outcome
        .files
        .extend(applied.done.into_iter().map(|done| match done {
            crate::commands::FixedFile::Retired(rel) => (rel, IndexState::Retired),
            crate::commands::FixedFile::Regenerated(rel) => (rel, IndexState::Staged),
        }));
    crate::commands::configure_again(manifest, extensions);
    // Compare the working copies with what the working tree needs. In a partial commit they rightly
    // differ from the staged files. If `generate` would refuse here, name none. See
    // `design@check@index-staged-write`.
    outcome.out_of_date = crate::commands::working_generated(manifest, checker, extensions)
        .unwrap_or_default()
        .into_iter()
        .filter(|(rel, text)| !crate::currency::is_current(&root.join(rel), text))
        .map(|(rel, _)| rel)
        .collect();
    Ok(outcome)
}

/// The generated files that the tree of Git's index needs. `check --fix` compares them with what it
/// is about to write.
///
/// `Ok(None)` means that there is no staged tree to protect: the index has conflicts, holds no
/// manifest as a regular file, or stops in phases 1 to 3. Return every other failure as an error.
/// Skipping the comparison in silence would let through the commit it guards against, per
/// `design@check@fix-refusal-mixed-state`.
pub(in crate::commands) fn staged_generated(
    root: &Path,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Option<Vec<(PathBuf, String)>>, String> {
    let unmerged = crate::git::unmerged(root).map_err(|e| {
        Unloadable::git(GitRead::UnmergedPaths, e)
            .refusal("the staged tree cannot be read", check::Judged::Index)
    })?;
    if !unmerged.is_empty() {
        return Ok(None);
    }
    // `init` in a repository with staged changes gets here, and so does a manifest that is not
    // staged yet.
    let listed = crate::git::snapshot_entries(root, crate::git::Source::Index).map_err(|e| {
        Unloadable::git(GitRead::Listing, e)
            .refusal("the staged tree cannot be read", check::Judged::Index)
    })?;
    if !listed.iter().any(|e| {
        let entry = e.entry();
        entry.kind == crate::git::EntryKind::File && entry.rel == Path::new(MANIFEST_NAME)
    }) {
        return Ok(None);
    }
    let (inside, _) = crate::model::listing::snapshot_checker_dirs(root, checker)
        .map_err(|e| format!("cannot read the project root: {e}"))?;
    let inside: Vec<&Path> = inside.iter().map(PathBuf::as_path).collect();
    let assembly = commit_tree(
        root,
        Source::Index,
        &inside,
        extensions,
        Depth::Gated,
        Purpose::Index,
    )
    .map_err(|e| e.refusal("the staged tree cannot be read", check::Judged::Index))?;
    if assembly.stopped.is_some() {
        return Ok(None);
    }
    let snapshot = assembly
        .snapshot
        .as_ref()
        .expect("a gated tree that passed the gate keeps its snapshot");
    generated_list(
        &assembly.manifest,
        &assembly.model,
        &assembly.inputs(),
        Tree::Snapshot(snapshot),
        extensions,
    )
    .map(Some)
    .map_err(|r| generated_refusal("the staged tree's generated files cannot be computed", r))
}

/// Why [`generated_files_of_commit`] gave no list of generated files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotGenerated {
    /// No writer would write over the commit's tree: its manifest is refused, its model stops in
    /// phases 1 to 3, Git refuses to say which of its paths are ignored, an extension cannot
    /// prepare over it, or its generated files cannot be computed, as when one would replace a file
    /// that somebody wrote. The reason, with its repair.
    Refused(String),
    /// Git or the file system failed to read what was needed, with the reason.
    Failed(String),
}

/// The generated files that the tree of `commit` needs, each with its path from `root` and its
/// text. `commit` is a full commit id. `checker` holds the source directories of the running
/// binary, as for every command.
///
/// The commit is read from Git without a checkout. Pages of the handbook are left out, so that
/// replaying a commit keeps the handbook its contributors read. A tree without a manifest is no
/// project and gives an empty list. See
/// `design@check@check-publishes-the-generated-files-of-a-commit`.
///
/// # Errors
///
/// [`NotGenerated::Refused`] where every writer would refuse the tree, and [`NotGenerated::Failed`]
/// where it cannot be read.
///
/// # Panics
///
/// When a tree that passed phases 1 to 3 kept no snapshot. That would be a defect of this crate.
pub fn generated_files_of_commit(
    root: &Path,
    commit: &ObjectId,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Vec<(PathBuf, String)>, NotGenerated> {
    let source = Source::Commit(commit);
    let listed = crate::git::snapshot_entries(root, source).map_err(|e| {
        NotGenerated::Failed(format!(
            "the tree of commit {commit} could not be listed: {e}"
        ))
    })?;
    if !listed.iter().any(|e| {
        let entry = e.entry();
        entry.kind == crate::git::EntryKind::File && entry.rel == Path::new(MANIFEST_NAME)
    }) {
        return Ok(Vec::new());
    }
    let (inside, _) = crate::model::listing::snapshot_checker_dirs(root, checker)
        .map_err(|e| NotGenerated::Failed(format!("cannot read the project root: {e}")))?;
    let inside: Vec<&Path> = inside.iter().map(PathBuf::as_path).collect();
    let lead = format!("the tree of commit {commit}");
    let assembly = commit_tree(
        root,
        source,
        &inside,
        extensions,
        Depth::Gated,
        Purpose::Index,
    )
    .map_err(|e| {
        // A failed read is Git's to repair and says nothing against the tree. Every other cause
        // counts as a refusal, and so will any variant added to `Unloadable`.
        let refusal = e.refusal(&lead, check::Judged::Commit);
        if matches!(e, Unloadable::Git { .. }) {
            NotGenerated::Failed(refusal)
        } else {
            NotGenerated::Refused(refusal)
        }
    })?;
    if let Some(report) = assembly
        .report
        .as_ref()
        .filter(|_| assembly.stopped.is_some())
    {
        return Err(NotGenerated::Refused(format!(
            "{lead} gives an incomplete model: {}. `{} commits` reports them",
            report.phase.stop_line(report.findings.len()),
            assembly.manifest.command()
        )));
    }
    let snapshot = assembly
        .snapshot
        .as_ref()
        .expect("a gated tree that passed the gate keeps its snapshot");
    generated_list(
        &assembly.manifest,
        &assembly.model,
        &assembly.inputs(),
        Tree::Snapshot(snapshot),
        extensions,
    )
    .map_err(|r| {
        NotGenerated::Refused(generated_refusal(
            &format!("{lead}'s generated files cannot be computed"),
            r,
        ))
    })
}

/// The generated files in a fixed order.
fn extra_generated(generated: &HashSet<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = generated.iter().cloned().collect();
    out.sort();
    out.dedup();
    out
}

/// Every generated file with its text, for a tree that has passed phases 1 to 3. `generate`,
/// `generate --staged`, `check --fix` and the replay of a commit all call this, per
/// `design@check@one-list-of-generated-files`.
///
/// A new kind of generated file also needs a line in `generated_paths` of
/// `path@model@src/index.rs`, which keeps it out of the walk, and a comparison in
/// `path@check@src/check/generated.rs`. Nothing fails to compile without them.
///
/// A refusal means that no file may be written, not only the one that caused it.
pub(in crate::commands) fn generated_list(
    manifest: &Manifest,
    model: &crate::Model,
    inputs: &crate::check::Inputs,
    tree: Tree,
    extensions: &mut [Box<dyn Extension>],
) -> Result<Vec<(std::path::PathBuf, String)>, Refused> {
    let mut generated = Vec::new();
    for extension in extensions.iter_mut() {
        let prepared = extension
            .prepare(manifest, model, tree, Purpose::Index)
            .map_err(|why| Refused {
                why,
                repair: crate::commands::EXTENSION_REPAIR.to_string(),
            })?;
        generated.extend(
            prepared
                .generated(model, manifest)
                .into_iter()
                .map(|g| (g.rel, g.text)),
        );
    }
    if let Some(refused) = crate::model::changelog::refusal(
        manifest,
        model,
        crate::model::changelog::WrittenTree {
            present: inputs.present,
            directories: inputs.directories,
            committed: inputs.committed,
            unreadable: inputs.generated_unreadable,
        },
    ) {
        return Err(refused);
    }
    generated.extend(crate::model::changelog::assembled_file(manifest, model));
    let collections =
        check::generated::collections(model, manifest, inputs).map_err(|why| Refused {
            why,
            repair: "repair the design sources or reading copy destinations before generating"
                .into(),
        })?;
    generated.extend(
        collections
            .into_iter()
            .map(|(path, text)| (path.to_path_buf(), text)),
    );
    let edition =
        check::handbook::edition(manifest, model, inputs, generated.iter().map(|(p, _)| p))
            .map_err(|why| Refused {
                why,
                repair: "repair the handbook sources and conflicting paths before regenerating"
                    .into(),
            })?;
    // Write the pages before those that link to them. If a write fails, nobody is sent to a page
    // that is not there.
    let mut pages = edition.into_iter().collect::<Vec<_>>();
    pages.sort_by_key(|(rel, _)| {
        if rel == Path::new("AGENTS.md") {
            2
        } else if rel.ends_with("README.md") {
            1
        } else {
            0
        }
    });
    generated.extend(pages);
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::link_file;

    /// A repository with a committed manifest and a file announced with `git add -N`.
    fn repository_with_an_intent_to_add_entry(tag: &str) -> tempfile::TempDir {
        let scratch = tempfile::TempDir::with_prefix(format!("klarch-history-{tag}-"))
            .expect("a scratch directory");
        let repo = scratch.path();
        let run = |args: &[&str]| {
            crate::git::git(repo).args(args).output().expect("git");
        };
        run(&["init", "-q"]);
        run(&["config", "user.name", "fixture"]);
        run(&["config", "user.email", "fixture@example.invalid"]);
        std::fs::write(repo.join(MANIFEST_NAME), "[project]\n").expect("a manifest");
        std::fs::write(repo.join("ita.md"), "# Intent to add\n").expect("a file");
        run(&["add", MANIFEST_NAME]);
        run(&["commit", "-qm", "base"]);
        run(&["add", "-N", "ita.md"]);
        scratch
    }

    /// A commit would not record a manifest announced with `git add -N`, though Git offers an empty
    /// blob for it. Reading that blob would judge the project by an empty manifest.
    #[test]
    fn an_intent_to_add_manifest_is_no_manifest_of_the_staged_tree() {
        let scratch = repository_with_an_intent_to_add_entry("ita-manifest");
        let repo = scratch.path();
        let run = |args: &[&str]| {
            crate::git::git(repo).args(args).output().expect("git");
        };
        run(&["rm", "-q", "--cached", MANIFEST_NAME]);
        run(&["add", "-N", MANIFEST_NAME]);
        let refused = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("no manifest is staged");
        assert_eq!(refused, Unloadable::ManifestAbsent);
        assert_eq!(refused.why(), format!("its tree holds no {MANIFEST_NAME}"));
        assert_eq!(
            refused.repair(check::Judged::Index),
            "stage knowledge-architect.toml"
        );
    }

    /// A repository that can commit, with nothing in it.
    fn empty_repository(tag: &str) -> tempfile::TempDir {
        let scratch = tempfile::TempDir::with_prefix(format!("klarch-history-{tag}-"))
            .expect("a scratch directory");
        let repo = scratch.path();
        for args in [
            &["init", "-q"][..],
            &["config", "user.name", "fixture"],
            &["config", "user.email", "fixture@example.invalid"],
        ] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        scratch
    }

    /// Telling someone to stage a manifest that the index already lists as a link would leave them
    /// with nothing to do.
    #[test]
    fn a_manifest_held_as_a_link_names_its_replacement_by_the_file() {
        let scratch = empty_repository("linked-manifest");
        let repo = scratch.path();
        let run = |args: &[&str]| {
            crate::git::git(repo).args(args).output().expect("git");
        };
        std::fs::create_dir_all(repo.join("conf")).expect("a directory");
        std::fs::write(repo.join("conf").join(MANIFEST_NAME), "[project]\n").expect("a manifest");
        link_file(
            Path::new("conf").join(MANIFEST_NAME),
            repo.join(MANIFEST_NAME),
        );
        run(&["add", "-A"]);
        run(&["commit", "-qm", "base"]);
        let head = crate::git::commit_of(repo, "HEAD").expect("a commit");

        let staged = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("a linked manifest is refused");
        assert_eq!(
            staged,
            Unloadable::ManifestLinked {
                link: Link::Symbolic
            }
        );
        assert_eq!(
            staged.why(),
            format!("its tree holds {MANIFEST_NAME} as a symbolic link")
        );
        assert_eq!(
            staged.repair(check::Judged::Index),
            "replace the link with the manifest file itself, and stage it"
        );
        let committed = read_tree(repo, Source::Commit(&head), &[], &mut [])
            .err()
            .expect("a linked manifest is refused");
        assert_eq!(committed, staged);
        let repair = committed.repair(check::Judged::Commit);
        assert!(
            repair.starts_with(
                "where the range reaches back before the commit that replaces the link with the \
                 manifest file itself"
            ),
            "{repair}"
        );

        run(&["rm", "-q", "--cached", MANIFEST_NAME]);
        let gitlink = format!("160000,{head},{MANIFEST_NAME}");
        run(&["update-index", "--add", "--cacheinfo", &gitlink]);
        let submodule = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("a gitlink manifest is refused");
        assert_eq!(
            submodule,
            Unloadable::ManifestLinked {
                link: Link::Submodule
            }
        );
        assert_eq!(
            submodule.why(),
            format!("its tree holds {MANIFEST_NAME} as a submodule")
        );
    }

    /// The manifest is staged already, so the repair must not be to stage it.
    #[test]
    fn a_staged_manifest_that_does_not_parse_names_its_correction() {
        let scratch = empty_repository("refused-manifest");
        let repo = scratch.path();
        std::fs::write(repo.join(MANIFEST_NAME), "[project\n").expect("a manifest");
        crate::git::git(repo)
            .args(["add", MANIFEST_NAME])
            .output()
            .expect("git");
        let refused = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("the manifest is refused");
        assert!(
            matches!(refused, Unloadable::ManifestRefused { .. }),
            "{refused:?}"
        );
        assert!(
            refused
                .why()
                .starts_with(&format!("its {MANIFEST_NAME} does not parse: ")),
            "{}",
            refused.why()
        );
        assert_eq!(
            refused.repair(check::Judged::Index),
            "correct knowledge-architect.toml as the reason says, and stage it"
        );
    }

    /// A repository whose one commit passes the first three phases, with the id of that commit and
    /// its manifest.
    fn committed_project(tag: &str) -> (tempfile::TempDir, ObjectId, Manifest) {
        let scratch = empty_repository(tag);
        let repo = scratch.path();
        for (rel, text) in [
            (
                MANIFEST_NAME,
                "[project]\nchecker-version = \"fixture\"\nname = \"tiny\"\ncomponents = []\n\n\
                 [walk]\nskip-dirs = []\nskip-files = []\nexclude = []\n\n\
                 [agents]\nharness = []\n",
            ),
            (
                "README.md",
                "# tiny\n\nA project of the tests of `commits`.\n",
            ),
            ("CLAUDE.md", "# tiny\n\nNothing holds of any code.\n"),
            ("docs/design/README.md", "# tiny: design\n\nNo decision.\n"),
            ("docs/goals.md", "# Goals: tiny\n\nNo goal.\n"),
            ("docs/open-issues/README.md", "# Open issues\n\nNone.\n"),
            ("docs/work/README.md", "# Plans\n\nNone.\n"),
        ] {
            let path = repo.join(rel);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            std::fs::write(&path, text).expect("a file");
        }
        for args in [&["add", "-A"][..], &["commit", "-qm", "base"]] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        let head = crate::git::commit_of(repo, "HEAD").expect("a commit");
        let manifest = Manifest::parse(
            repo,
            &std::fs::read_to_string(repo.join(MANIFEST_NAME)).expect("the manifest"),
        )
        .expect("a declaration");
        (scratch, head, manifest)
    }

    /// An extension that generates the file `rel`, and refuses to prepare unless `prepares` is set.
    struct Generating {
        rel: &'static str,
        prepares: bool,
    }

    impl Extension for Generating {
        fn tables(&self) -> &'static [&'static str] {
            &[]
        }
        fn resolve(&mut self, _: &Manifest) -> crate::extension::Resolution {
            let mut resolution = crate::extension::Resolution::default();
            resolution.generated.push(PathBuf::from(self.rel));
            resolution
        }
        fn checks(&self) -> &'static [&'static str] {
            &[]
        }
        fn dump(&self, _: &crate::Model) -> Vec<crate::model::table::DumpRow> {
            Vec::new()
        }
        fn prepare(
            &mut self,
            _: &Manifest,
            _: &crate::Model,
            _: Tree<'_>,
            _: Purpose,
        ) -> Result<Box<dyn Prepared>, String> {
            if self.prepares {
                Ok(Box::new(GeneratingPrepared(self.rel)))
            } else {
                Err("the extension's own reason".to_string())
            }
        }
    }

    struct GeneratingPrepared(&'static str);

    impl Prepared for GeneratingPrepared {
        fn check(
            &self,
            _: &crate::Model,
            _: &Manifest,
            _: &crate::extension::Inputs,
        ) -> crate::extension::ExtensionReport {
            crate::extension::ExtensionReport::default()
        }
        fn check_message(&self, _: &crate::model::Document) -> Vec<Finding> {
            Vec::new()
        }
        fn generated(&self, _: &crate::Model, _: &Manifest) -> Vec<crate::extension::Generated> {
            vec![crate::extension::Generated {
                rel: PathBuf::from(self.0),
                text: "listing\n".to_string(),
                action: "regenerate it",
            }]
        }
    }

    fn configured(
        manifest: &mut Manifest,
        rel: &'static str,
        prepares: bool,
    ) -> Vec<Box<dyn Extension>> {
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Generating { rel, prepares })];
        crate::extension::configure(manifest, &mut extensions);
        extensions
    }

    /// Two places prepare extensions over a snapshot, for several commands. The user needs the
    /// extension's own reason and the repair from each, and not advice about Git.
    #[test]
    fn an_extension_that_cannot_prepare_over_a_snapshot_names_its_repair() {
        let (scratch, head, mut manifest) = committed_project("unpreparable");
        let repo = scratch.path();
        let reason = format!(
            "the extension's own reason\n       {}",
            crate::commands::EXTENSION_REPAIR
        );
        assert_eq!(
            crate::commands::EXTENSION_REPAIR,
            "repair what the extension's reason names, and run again"
        );

        let mut extensions = configured(&mut manifest, "nowhere/listing.md", false);
        assert_eq!(
            check_staged(&manifest, &[], &mut extensions).err(),
            Some(format!("the staged tree cannot be judged: {reason}"))
        );
        let mut extensions = configured(&mut manifest, "nowhere/listing.md", false);
        assert_eq!(
            index_staged(&manifest, &[], &mut extensions).err(),
            Some(format!(
                "the staged tree's generated files cannot be computed: {reason}"
            ))
        );
        let mut extensions = configured(&mut manifest, "nowhere/listing.md", false);
        assert_eq!(
            staged_generated(repo, &[], &mut extensions),
            Err(format!(
                "the staged tree's generated files cannot be computed: {reason}"
            ))
        );
        let mut extensions = configured(&mut manifest, "nowhere/listing.md", false);
        let refused = commit_tree(
            repo,
            Source::Commit(&head),
            &[],
            &mut extensions,
            Depth::Judged,
            Purpose::Commit,
        )
        .err()
        .expect("the commit's tree does not load");
        assert_eq!(
            refused,
            Unloadable::ExtensionUnprepared {
                reason: "the extension's own reason".to_string()
            }
        );
        assert_eq!(
            refused.repair(check::Judged::Commit),
            crate::commands::EXTENSION_REPAIR
        );
    }

    /// Reporting a file that is there as missing would send the reader looking for it. The text
    /// alone cannot tell the two apart, since a file that is not UTF-8 has none.
    #[test]
    fn a_committed_generated_file_that_is_not_utf8_is_unreadable_and_not_missing() {
        let (scratch, _, mut manifest) = committed_project("generated-not-utf8");
        let repo = scratch.path();
        std::fs::write(repo.join("listing.md"), b"caf\xe9\n").expect("a file");
        for args in [&["add", "listing.md"][..], &["commit", "-qm", "listing"]] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        let head = crate::git::commit_of(repo, "HEAD").expect("a commit");
        let mut extensions = configured(&mut manifest, "listing.md", true);
        let tree = commit_tree(
            repo,
            Source::Commit(&head),
            &[],
            &mut extensions,
            Depth::Judged,
            Purpose::Commit,
        )
        .expect("the commit's tree loads");
        let on: Vec<String> = tree
            .trouble
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new("listing.md"))
            .map(|f| f.texts(&crate::model::RenderContext::default()).0)
            .collect();
        assert_eq!(on, vec!["the generated file cannot be read as UTF-8 text"]);
    }

    /// The material of a plan keeps old citations and binary files. Judging it would fail the
    /// commit, and dropping it from the survey would break links to it.
    #[test]
    fn a_commit_s_tree_walks_no_plan_material_and_still_holds_it() {
        let (scratch, _, _) = committed_project("plan-material");
        let repo = scratch.path();
        let plan = repo.join("docs/work/a-plan");
        std::fs::create_dir_all(plan.join("material")).expect("a directory");
        std::fs::write(
            plan.join("README.md"),
            "# A plan\n\nIts [notes](material/notes.md) and [figure](material/figure.bin).\n",
        )
        .expect("a file");
        std::fs::write(
            plan.join("material/notes.md"),
            "# Notes\n\nOnce cited `design@nowhere@gone`.\n",
        )
        .expect("a file");
        std::fs::write(plan.join("material/figure.bin"), b"caf\xe9\0\n").expect("a file");
        for args in [&["add", "-A"][..], &["commit", "-qm", "plan"]] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        let head = crate::git::commit_of(repo, "HEAD").expect("a commit");
        let tree = commit_tree(
            repo,
            Source::Commit(&head),
            &[],
            &mut [],
            Depth::Judged,
            Purpose::Commit,
        )
        .expect("the commit's tree loads");
        let material = Path::new("docs/work/a-plan/material");
        assert!(
            tree.model
                .documents()
                .iter()
                .all(|d| !d.rel.starts_with(material)),
            "material walked"
        );
        let on: Vec<String> = tree
            .trouble
            .iter()
            .filter(|f| f.path().is_some_and(|p| p.starts_with(material)))
            .map(|f| f.texts(&crate::model::RenderContext::default()).0)
            .collect();
        assert_eq!(on, Vec::<String>::new());
        for rel in ["notes.md", "figure.bin"] {
            assert!(
                tree.survey.present.contains(&material.join(rel)),
                "{rel} absent"
            );
        }
    }

    /// The user can stage a file in that directory or send the generated file elsewhere. Creating
    /// the directory on disk would not help, since the index holds no directories.
    #[test]
    fn index_staged_names_the_repair_of_a_destination_whose_directory_is_not_staged() {
        let (_scratch, _, mut manifest) = committed_project("nowhere-staged");
        let mut extensions = configured(&mut manifest, "nowhere/listing.md", true);
        assert_eq!(
            index_staged(&manifest, &[], &mut extensions).err(),
            Some(
                "nowhere: the directory this file is generated into is not in the staged tree. \
                 Nothing was written.\n       stage a file under that directory, or give the \
                 file a path in a directory the staged tree holds: by the configuration of the \
                 extension that generates it, or by `[changelog] assembled` for the assembled \
                 changelog"
                    .to_string()
            )
        );
    }

    /// An extension must not take the empty blob that Git names for a file announced with `git add
    /// -N` for a file of the tree.
    #[test]
    fn a_snapshot_names_no_blob_for_a_path_it_does_not_hold() {
        let scratch = repository_with_an_intent_to_add_entry("ita-object");
        let repo = scratch.path();
        let listed = crate::git::snapshot_entries(repo, Source::Index).expect("the snapshot");
        let oids = oids_by_path(&listed);
        let snapshot = Snapshot::new(repo, Source::Index, oids, Default::default());
        let named = crate::git::rev_parse(repo, &format!(":./{MANIFEST_NAME}"))
            .expect("asked")
            .map(|id| id.to_string());
        assert!(named.is_some());
        assert_eq!(snapshot.object_id(Path::new(MANIFEST_NAME)), named);
        assert!(!snapshot.holds(Path::new("ita.md")));
        assert_eq!(snapshot.object_id(Path::new("ita.md")), None);
    }

    /// Git lists a conflicted path once for each version, and the user needs its name once.
    #[test]
    fn an_unmerged_index_is_refused_naming_each_path_once() {
        let scratch = tempfile::TempDir::with_prefix("klarch-history-unmerged-")
            .expect("a scratch directory");
        let repo = scratch.path();
        let run = |args: &[&str]| {
            let _ = crate::git::git(repo).args(args).accept(1).output();
        };
        run(&["init", "-q"]);
        run(&["config", "user.name", "fixture"]);
        run(&["config", "user.email", "fixture@example.invalid"]);
        for (branch, text) in [(None, "base\n"), (Some("side"), "side\n"), (None, "main\n")] {
            match branch {
                Some(name) => run(&["checkout", "-qb", name]),
                None if text == "main\n" => run(&["checkout", "-q", "-"]),
                None => {}
            }
            std::fs::write(repo.join("c.md"), text).expect("a file");
            std::fs::write(repo.join("d.md"), text).expect("a file");
            run(&["add", "-A"]);
            run(&["commit", "-qm", text.trim()]);
        }
        run(&["merge", "-q", "side"]);
        let refused = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("an unmerged index is refused");
        assert_eq!(
            refused,
            Unloadable::Unmerged {
                paths: vec![PathBuf::from("c.md"), PathBuf::from("d.md")]
            }
        );
        assert_eq!(refused.why(), "the index holds unmerged paths: c.md, d.md");
        assert!(refused
            .repair(check::Judged::Index)
            .starts_with("resolve each conflict"));
    }
}
