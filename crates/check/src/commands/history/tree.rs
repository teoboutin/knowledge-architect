//! The snapshot of a tree read from git objects, assembled into a model and judged as far as its
//! caller asks, and the commands over it that judge no message: `check --staged` and
//! `index --staged`, which assemble the tree git's index would commit, per
//! `design@check@staged-tree-source`, and the comparison of `check --fix`; with the one list of
//! the generated files every writer and the `generated` check take, per
//! `design@check@one-list-of-generated-files`.
//!
//! A child of the module of commit messages, which judges each message against a tree assembled
//! here: the parent names the items marked `pub(super)`, the reach they had as its private items.
//! The commands, and `generated_list`, keep the reach they had in the module of the commands,
//! through the parent's re-export.

use crate::commands::outcome::{IndexOutcome, IndexState, Judgement};
use crate::model::changelog::Refused;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::check::{self, Inputs};
use crate::extension::{Extension, Prepared, Purpose, Snapshot, Tree};
use crate::git::Source;
use crate::model::listing::Survey;
use crate::model::table::Anchors;
use crate::model::{slashed, MANIFEST_NAME};
use crate::{Finding, Manifest, Model};

// ---------------------------------------------------------------------------------------
// The snapshot assembled
// ---------------------------------------------------------------------------------------

/// Everything one snapshot contributes to judging a message written against it, or to judging
/// and generating over the tree git's index would commit.
///
/// Held together because `Inputs` borrows every field of it: a check is a pure function over
/// the model, so whatever it needs about the tree is gathered once and handed in.
pub(super) struct Assembly {
    pub(super) manifest: Manifest,
    pub(super) model: Model,
    /// Each extension prepared for this tree, with its check names; empty for a tree assembled
    /// for its references alone.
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
    /// Whether the working tree's ignore rules cover the machine-local instruction file at the
    /// root, under the `claude` harness.
    pub(super) local_document_ignored: Option<bool>,
    /// Whether the tree is a commit's that holds the machine-local instruction file at the root,
    /// under the `claude` harness.
    pub(super) local_document_committed: bool,
    /// What is wrong with the tree itself: every check's findings at `Depth::Judged`, the
    /// findings of phases 1 to 3 at `Depth::Gated`, nothing at `Depth::References`.
    pub(super) trouble: Vec<Finding>,
    /// The phase the tree's run stopped in, where it stopped before the last: its entity
    /// table is then incomplete, and a message judged against it is judged against nothing.
    pub(super) stopped: Option<check::Phase>,
    /// Whether the installed files are compared against `shipped`: under `check --staged`,
    /// never under `commits`.
    pub(super) compare_installed: bool,
    /// The agent files the running binary ships; empty where nothing is compared.
    pub(super) shipped: Vec<(PathBuf, String)>,
    /// The tree assembled: the index's under `check --staged` and `index --staged`, a commit's
    /// under `commits`.
    pub(super) judged: check::Judged,
    /// The whole report of a judged tree, or of its stop, for a caller that prints it as `check`
    /// does; `None` for a tree assembled for its references alone.
    pub(super) report: Option<check::Report>,
    /// The snapshot the extensions were prepared over, kept for a caller that asks them for
    /// their generated files; `None` where no extension was prepared.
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
            // A commit's installed files are not compared: the running binary ships its own
            // version's text, and an older commit's installed set would fail against it with no
            // repair a commit in history can take. `check` on the working tree enforces them,
            // per `design@check@only-check-compares-installed-files`, and so does `check --staged`, whose
            // snapshot is the next commit, judged as a clean checkout of it would be.
            installed: if self.compare_installed {
                &self.survey.installed
            } else {
                &[]
            },
            shipped: &self.shipped,
            unlisted_shipped: &[],
            local_document_ignored: self.local_document_ignored,
            local_document_committed: self.local_document_committed,
            judged: self.judged,
        }
    }
}

/// The tree a snapshot of `source` is, as a check names its repairs for it.
fn judged_of(source: Source) -> check::Judged {
    match source {
        Source::Index => check::Judged::Index,
        Source::Commit(_) => check::Judged::Commit,
    }
}

// ---------------------------------------------------------------------------------------
// One commit's tree
// ---------------------------------------------------------------------------------------

/// Why a commit's tree could not be assembled at all, and the repair that fits that cause.
///
/// Distinct from a tree that assembled and failed its checks: the first is reported as
/// `its tree does not load`, which is what a commit whose manifest the tip checker refuses
/// produces, and the second names its finding count. **The repair is chosen where the cause is
/// known**, since the causes need different ones, per `principle@finding-names-the-repair`: a
/// manifest the index lacks is staged, one a commit lacks is a history edit, and a git read
/// that fails is repaired as git's reason says.
pub(super) struct Unloadable {
    pub(super) why: String,
    pub(super) repair: String,
}

/// A tree whose generated files cannot be written, as `generated_list` refuses it.
impl From<crate::model::changelog::Refused> for Unloadable {
    fn from(refused: crate::model::changelog::Refused) -> Self {
        Unloadable {
            why: refused.why,
            repair: refused.repair,
        }
    }
}

/// Why a listed file has no bytes where its blob was asked for and git answered nothing: git's
/// object store lacks the blob, as in a repository an object was lost from, and the repair,
/// `NO_BLOB_REPAIR`, is git's, whatever the walk would make of the file.
const NO_BLOB: &str = "git's object store holds no blob for this tree entry";

/// The repair of [`NO_BLOB`]. A file outside the walk carries the statement alone, and `tree`
/// names this repair beside the one of a file the working tree refuses.
const NO_BLOB_REPAIR: &str = "restore the missing object, which `git fsck` names, from a remote \
     or another clone that holds it";

/// The repair of a git read that fails: git's reason names what failed, a missing object, a
/// lock, a corrupt index or a git too old, and nothing in the project is the cause.
const GIT_REPAIR: &str = "repair what git's reason names, and run again";

/// The repair of a refused staging of the generated files, whose reason is git's or names the
/// change to the index that lifts it.
const STAGE_REPAIR: &str = "repair what the reason names, and run again";

impl Unloadable {
    fn git(why: String) -> Self {
        Unloadable {
            why,
            repair: GIT_REPAIR.into(),
        }
    }

    /// The error of a command that cannot run over the staged tree: the statement on the
    /// first line, the repair under it, indented under the `error: ` its caller prints.
    fn refusal(&self, lead: &str) -> String {
        format!("{lead}: {}\n       {}", self.why, self.repair)
    }
}

/// What is wrong with a snapshot's manifest, as far as its repair depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ManifestFault {
    /// The snapshot holds no entry at the manifest's path, or only an intent-to-add one.
    Absent,
    /// The snapshot holds a symbolic link or a gitlink at the manifest's path, which is read as
    /// no document: the file is there on disk, so staging it is no repair.
    Linked,
    /// The manifest is there and the tip checker refuses it.
    Refused,
}

/// The repair of a manifest a snapshot lacks, holds as a link, or holds in a form the tip checker
/// refuses.
///
/// The index's is staged, replaced by the file itself, or corrected. A commit's is a history edit,
/// per `design@check@every-commit-judged-by-the-tip-checker`, unless the range reaches back before
/// the commit that gave the manifest its present form, where the range is what is wrong.
fn manifest_repair(source: Source, fault: ManifestFault) -> &'static str {
    match (source, fault) {
        (Source::Index, ManifestFault::Absent) => "stage knowledge-architect.toml",
        (Source::Index, ManifestFault::Linked) => {
            "replace the link with the manifest file itself, and stage it"
        }
        (Source::Index, ManifestFault::Refused) => {
            "correct knowledge-architect.toml as the reason says, and stage it"
        }
        (Source::Commit(_), ManifestFault::Absent) => {
            "where the range reaches back before the commit that adds the manifest, start it \
             after that commit; otherwise put the manifest in the branch's first commit, or \
             squash the branch"
        }
        (Source::Commit(_), ManifestFault::Linked) => {
            "where the range reaches back before the commit that replaces the link with the \
             manifest file itself, start it after that commit; otherwise put that replacement in \
             the branch's first commit, or squash the branch"
        }
        (Source::Commit(_), ManifestFault::Refused) => {
            "where the range reaches back before the commit that gives the manifest a form the \
             tip checker reads, start it after that commit; otherwise put that change in the \
             branch's first commit, or squash the branch"
        }
    }
}

/// Everything read from one snapshot, before the checks run over it.
struct FromTree {
    manifest: Manifest,
    /// Every path of the tree, the symlink and gitlink entries included.
    listing: Vec<PathBuf>,
    /// The symlink and gitlink entries, which are read as no document.
    links: Vec<crate::git::Entry>,
    blobs: std::collections::BTreeMap<PathBuf, String>,
    /// The wanted blobs whose bytes are not UTF-8, as the survey reads them: binary, or text
    /// decoded lossily, as `check` reads the same file on disk. Read by the survey alone; a
    /// walked path here is still a document with no text.
    not_text: std::collections::BTreeMap<PathBuf, crate::model::listing::Outside>,
}

/// Read one snapshot, a commit's tree or the one git's index would commit: its manifest,
/// configured against the extensions, its listing, and
/// the text of everything the walk or the inverse assertion reads.
///
/// Deliberately not the whole tree. A path under a skipped directory, an excluded path and a
/// skipped file are read by no family, and the corpus alone is two megabytes at every commit
/// in the range. **A manifest carrying a phase-1 complaint reads nothing further**: the tree
/// stops at phase 1, and nothing it holds is judged or read as a parent.
fn read_tree(
    root: &Path,
    source: Source,
    generated_extra: &[PathBuf],
    extensions: &mut [Box<dyn Extension>],
) -> Result<FromTree, Unloadable> {
    // **An unmerged index has no tree to commit**: a conflicted merge or rebase leaves it, and
    // git refuses `commit` there. Asked before the listing, which would meet the same paths as
    // `U` rows and name only the first.
    if source == Source::Index {
        let unmerged = crate::git::unmerged(root)
            .map_err(|e| Unloadable::git(format!("its unmerged paths could not be listed: {e}")))?;
        if !unmerged.is_empty() {
            let names: Vec<String> = unmerged
                .iter()
                .map(|p| crate::model::escaped(&slashed(p)))
                .collect();
            return Err(Unloadable {
                why: format!("the index holds unmerged paths: {}", names.join(", ")),
                repair: "resolve each conflict and stage the result, or abort the merge or the \
                         rebase that left them"
                    .into(),
            });
        }
    }
    let entries: Vec<crate::git::Entry> = crate::git::snapshot_entries(root, source)
        .map_err(|e| Unloadable::git(format!("its tree could not be listed: {e}")))?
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
    // A manifest held as a link is told apart from an absent one: the file is on disk, and on the
    // working tree `check` follows the link, so "stage it" would name a repair already done.
    if let Some(link) = links.iter().find(|e| e.rel == manifest_rel) {
        let what = match link.kind {
            crate::git::EntryKind::Gitlink => "a submodule",
            _ => "a symbolic link",
        };
        return Err(Unloadable {
            why: format!("its tree holds {MANIFEST_NAME} as {what}"),
            repair: manifest_repair(source, ManifestFault::Linked).into(),
        });
    }
    // Asked of the listing first: git names a blob for a path the snapshot does not hold, the
    // empty blob for an intent-to-add entry, and a manifest read from it would be an empty one.
    if !files.contains(&manifest_rel) {
        return Err(Unloadable {
            why: format!("its tree holds no {MANIFEST_NAME}"),
            repair: manifest_repair(source, ManifestFault::Absent).into(),
        });
    }
    let declaration = crate::git::blobs(root, source, std::slice::from_ref(&manifest_rel))
        .map_err(|e| Unloadable::git(format!("its {MANIFEST_NAME} could not be read: {e}")))?;
    let Some(text) = declaration.get(&manifest_rel) else {
        return Err(Unloadable {
            why: format!("its tree holds no {MANIFEST_NAME}"),
            repair: manifest_repair(source, ManifestFault::Absent).into(),
        });
    };
    let mut manifest = Manifest::parse(root, text).map_err(|e| Unloadable {
        why: format!("its {MANIFEST_NAME} does not parse: {e}"),
        repair: manifest_repair(source, ManifestFault::Refused).into(),
    })?;
    // Configured against this commit's own manifest, so the files its extensions generate
    // are left out of its walk and read as committed, and a table it refuses is its phase 1.
    crate::extension::configure(&mut manifest, extensions);
    if !manifest.complaints().is_empty() {
        return Ok(FromTree {
            manifest,
            listing,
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
    // The installed copies define the installed entities whatever the walk rows say, as
    // `Model::build` reads them off the disk, so a skip over the installer's namespace leaves
    // `check` and `commits` judging one tree alike. The index's snapshot compares every
    // installed file's bytes, as `check` does on disk, so it reads every one, skipped or not.
    wanted.extend(
        files
            .iter()
            .filter(|rel| {
                manifest.owned(rel)
                    && (source == Source::Index || rel.extension().is_some_and(|e| e == "md"))
            })
            .cloned(),
    );
    // So do the frozen files, as `Model::build` reads them whatever the walk rows say.
    wanted.extend(
        files
            .iter()
            .filter(|rel| crate::model::listing::frozen_document(&manifest, rel))
            .cloned(),
    );
    wanted.sort();
    wanted.dedup();
    let mut blobs = std::collections::BTreeMap::new();
    let mut not_text = std::collections::BTreeMap::new();
    for (rel, bytes) in crate::git::blob_bytes(root, source, &wanted)
        .map_err(|e| Unloadable::git(format!("its blobs could not be read: {e}")))?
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
        links,
        blobs,
        not_text,
    })
}

/// How much of a tree the caller needs.
///
/// A tree used only to resolve a message's references needs its entity table and the facts a
/// path reference asks about, and nothing else: no release parsed, no family run. That is
/// every parent tree, and parsing the corpus is the single largest cost in the run.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Depth {
    /// The entity table and the path facts. Nothing is judged.
    References,
    /// Everything: every check of `check`, and each extension prepared for the snapshot with the
    /// caller's purpose.
    Judged,
    /// Phases 1 to 3, the gate a writer passes before it writes, and the snapshot kept for the
    /// writer. No extension is prepared: the writer prepares them for what it generates.
    Gated,
}

/// Assemble one tree into a model, and judge it as far as `depth` asks.
///
/// **An extension is prepared for a snapshot, not for a checkout**, with `purpose`. A check
/// whose subject is filesystem state has no subject in a snapshot, and one that would read the
/// whole archive at every step of the range decides nothing about the commit's tree and its
/// message, which a commit's assembly exists to judge; the extension leaves both out, per
/// `design@check@extension-leaves-out-checks-not-about-the-tree`.
///
/// **The index's snapshot is judged as `check` would judge a clean checkout of it**: its
/// installed files are compared against the running binary's shipped set, and the files git
/// both tracks and ignores are reported, since the index is what that question is about.
pub(super) fn commit_tree(
    root: &Path,
    source: Source,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
    depth: Depth,
    purpose: Purpose,
) -> Result<Assembly, Unloadable> {
    let read = read_tree(root, source, &[], extensions)?;
    let manifest = read.manifest;
    if !manifest.complaints().is_empty() {
        // Phase 1 failed, so no blob was read and nothing is assembled: the tree is judged no
        // further, and it serves as no parent, per
        // `design@check@message-references-resolve-in-either-tree`; the range walk keeps no parent
        // for it. The early return in `read_tree` changes no verdict and is what saves reading the
        // blobs.
        let model = Model::from_documents(Vec::new());
        let survey = crate::model::listing::from_listing(&manifest, &model, &[], &[], |_| {
            crate::model::listing::Outside::Missing
        });
        let trouble = if depth != Depth::References {
            manifest.complaints().to_vec()
        } else {
            Vec::new()
        };
        let report = (depth != Depth::References).then(|| {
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
            local_document_ignored: None,
            local_document_committed: false,
            trouble: trouble.into_iter().map(Finding::from).collect(),
            stopped: Some(check::Phase::Resolution),
            compare_installed: false,
            shipped: Vec::new(),
            judged: judged_of(source),
            report,
            snapshot: None,
        });
    }
    // The commit's own listing places its entry anchors, so the register options read below
    // and the ignore questions asked of this tree follow the homes of the tree it commits rather
    // than the working tree's.
    let anchors = Anchors::of(&manifest, &read.listing);
    // The walk reads through no symlink and no gitlink, so the files alone are walked.
    let files: Vec<PathBuf> = read
        .listing
        .iter()
        .filter(|rel| !read.links.iter().any(|e| e.rel == **rel))
        .cloned()
        .collect();
    // The changelog crates are read from the commit's own `Cargo.toml` blobs, before the walk, as
    // `Model::build` reads them off the disk: they decide whether the assembled changelog is a
    // generated path, per `design@model@changelog-crates-read-before-the-walk`. Over the files
    // alone, as `Model::build` lists them, so a `Cargo.toml` held as a symlink is no crate's in
    // either tree; a blob that is not text answers as a file on disk that is not, and a listed file
    // with no blob as one the tree does not hold.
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
    // An installed file leaves the walk as a generated one does, per
    // `design@check@installed-files-outside-the-walk`. A commit's installed files are not compared, but
    // `read_tree` reads their blobs with every other unskipped file, and the survey keeps their
    // text.
    let installed: Vec<PathBuf> = files
        .iter()
        .filter(|f| manifest.owned(f))
        .cloned()
        .collect();
    // A frozen file leaves the walk by construction too, and defines what it defines as an
    // installed copy does, from the commit's own blobs.
    let frozen: Vec<PathBuf> = files
        .iter()
        .filter(|f| crate::model::listing::frozen_file(&manifest, f))
        .cloned()
        .collect();
    let mut excluded = generated.clone();
    excluded.extend(installed.iter().cloned());
    excluded.extend(frozen.iter().cloned());
    let walked =
        crate::model::listing::live_files(Path::new(""), manifest.walk(), &files, &excluded);
    let mut blobs = read.blobs;
    // The generated indexes and the per-instance options sit outside the walk and are read by
    // the caller, exactly as `check` reads them off the filesystem.
    let mut extra: Vec<PathBuf> = generated.iter().cloned().collect();
    for (_, _, home) in anchors.instances() {
        extra.push(home.config.clone());
    }
    let mut not_text = read.not_text;
    extra.retain(|rel| {
        read.listing.contains(rel) && !blobs.contains_key(rel) && !not_text.contains_key(rel)
    });
    // Read as bytes, so a file whose bytes are not UTF-8 is kept as such, as `read_tree` keeps
    // one, rather than read as absent: a register's options read as absent would declare no
    // group.
    for (rel, bytes) in crate::git::blob_bytes(root, source, &extra)
        .map_err(|e| Unloadable::git(format!("its generated files could not be read: {e}")))?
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
            // A tree entry the batch answered nothing for is a blob whose bytes are not UTF-8,
            // or one git's object store does not hold. It is kept as an empty document carrying
            // the reason, the way `Model::build` keeps an unreadable file, so it is reported
            // rather than silently absent.
            None => missing.push(rel.clone()),
        }
    }
    let mut model = Model::from_documents_under(docs, checker);
    model.set_changelog_crates(changelog_crates);
    // The commit's own installed copies define its installed entities, so a commit is judged
    // against the set it holds rather than the one the running binary ships.
    model.set_installed(
        installed
            .iter()
            .filter(|rel| rel.extension().is_some_and(|e| e == "md"))
            .filter_map(|rel| blobs.get(rel).map(|text| (rel.clone(), text.clone())))
            .collect(),
    );
    model.set_frozen(
        frozen
            .iter()
            .filter(|rel| crate::model::listing::frozen_document(&manifest, rel))
            .filter_map(|rel| blobs.get(rel).map(|text| (rel.clone(), text.clone())))
            .collect(),
    );
    // The two causes need two repairs, per `principle@finding-names-the-repair`: bytes that
    // are not UTF-8 are a file to re-encode or to keep out of the walk, and an absent object is
    // the repository's to restore.
    for rel in missing {
        if not_text.contains_key(&rel) {
            model.push_not_utf8(rel);
        } else {
            model.push_unreadable(rel, NO_BLOB.to_string(), NO_BLOB_REPAIR.to_string());
        }
    }

    let judging = depth != Depth::References;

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
                // The same binary test `check` applies on disk: a NUL is valid UTF-8, so a blob
                // that decoded may still be binary.
                Some(text) => crate::model::listing::Outside::from_bytes(text.as_bytes()),
                None => not_text.get(rel).cloned().unwrap_or_else(|| {
                    crate::model::listing::Outside::Unreadable(NO_BLOB.to_string())
                }),
            }
        });
    // **The ignore rules are the working tree's.** `git check-ignore` reads the `.gitignore`
    // files that are on disk and has no form that asks a historical tree, so a commit whose
    // ignore rules differ from today's is judged against today's. What that can cost is a
    // path reference asserted where the commit's own rules would have exempted it — a finding
    // rather than a silence, which fails the range; a branch that changes its ignore rules
    // orders its commits for it, per `design@check@a-commit-message-is-a-document`.
    let queries = crate::model::resolve::ignore_queries(&model, &anchors);
    let ignored = crate::git::ignored(root, &queries).map_err(|e| Unloadable {
        why: format!("its ignore rules could not be asked: {e}"),
        repair: super::IGNORE_REPAIR.into(),
    })?;
    // Asked of the working tree's rules, as the batch above is and for the same reason, so every
    // tree of a run gets the verdict `check` gives on the working tree, and the one repair, a
    // line in the working tree's `.gitignore`, clears it for all of them.
    let local_document_ignored = crate::model::foundation::local_document_ignored(&manifest)
        .map_err(|e| {
            Unloadable::git(format!(
                "whether its ignore rules cover the local instruction file could not be asked: {e}"
            ))
        })?;
    // A commit holds no index, so a file it holds under rules that cover it is no tracked and
    // ignored file, and the rules alone would pass it: whether its tree holds the file is asked of
    // the tree itself. The index and the working tree are answered through the rules.
    let local_document_committed = matches!(source, Source::Commit(_))
        && manifest.serves_claude()
        && read
            .listing
            .contains(&PathBuf::from(crate::model::declared::LOCAL_AGENT_DOCUMENT));
    let staged = source == Source::Index;
    // A commit holds no index, so nothing is both tracked and ignored in a tree; the index's
    // snapshot is the index, and the question is asked of it as `check` asks it.
    let tracked_and_ignored = if staged {
        crate::git::tracked_and_ignored(root).map_err(|e| {
            Unloadable::git(format!(
                "its tracked and ignored files could not be listed: {e}"
            ))
        })?
    } else {
        Vec::new()
    };
    let shipped = if staged {
        crate::agents::shipped(&manifest)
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
        local_document_ignored,
        local_document_committed,
        trouble: Vec::new(),
        stopped: None,
        compare_installed: staged,
        shipped,
        judged: judged_of(source),
        report: None,
        snapshot: None,
    };
    if !judging {
        return Ok(assembly);
    }
    // The phases, as `check` runs them: a tree that stops in one of the first three carries
    // that phase's findings as its trouble and is judged no further.
    let report = match check::foundation(&assembly.model, &assembly.manifest, &assembly.inputs()) {
        Err(stop) => {
            assembly.stopped = Some(stop.phase);
            check::Report::stopped(stop, &assembly.model)
        }
        Ok(()) if depth == Depth::Gated => {
            assembly.snapshot = Some(Snapshot::new(root, source, read.listing, blobs));
            return Ok(assembly);
        }
        Ok(()) => {
            // The foundation passed, so each extension reads what it needs from this
            // snapshot's git objects now, and a tree that stopped earlier read nothing.
            let snapshot = Snapshot::new(root, source, read.listing, blobs);
            for extension in extensions.iter_mut() {
                let prepared = extension
                    .prepare(
                        &assembly.manifest,
                        &assembly.model,
                        Tree::Snapshot(&snapshot),
                        purpose,
                    )
                    .map_err(|why| Unloadable {
                        why,
                        repair: crate::commands::EXTENSION_REPAIR.into(),
                    })?;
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

/// `check --staged`: every check, over the tree git's index would commit, judged as `check`
/// judges, with the tree named for the `tree:` line.
///
/// A staged tree that cannot be assembled, an unmerged index among them, is a could-not-run.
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
    .map_err(|e| e.refusal("the staged tree cannot be judged"))?;
    let mut report = assembly
        .report
        .expect("a tree assembled at `Depth::Judged` carries its report");
    report.structure.checker_sources = named;
    // A session that runs this before staging anything judges the previous commit's tree,
    // and is told so rather than reading a pass as a verdict on its edits.
    let tree = if crate::git::index_differs_from_head(root).map_err(|e| e.to_string())? {
        "staged"
    } else {
        "staged (nothing staged: the tree of HEAD)"
    };
    Ok(crate::commands::judgement(
        report,
        &assembly.model,
        Some(tree),
    ))
}

/// `index --staged`: write each generated file the tree git's index would commit needs into the
/// index, and touch no working-tree file.
///
/// **A writer refuses over an incomplete model**, as `index` does over the working tree: the
/// staged tree is gated on phases 1 to 3, and a stop writes nothing. Every destination is checked
/// against the staged listing before any is written: a generated path the index holds as a
/// symlink or a gitlink, or whose directory the staged tree does not hold, is refused. Every entry
/// is then staged in one locked write, so a refusal of git's lock leaves the index as it was.
/// Each of those refusals is exit 2, which promises an index as the caller left it.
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
    .map_err(|e| e.refusal("the staged tree cannot be read"))?;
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
    .map_err(|r| {
        Unloadable::from(r).refusal("the staged tree's generated files cannot be computed")
    })?;
    // A generated path the index holds as a symlink or a gitlink needs no refusal here: phase 2
    // reports every such entry no walk row keeps, so the gate above has stopped, and one a row
    // keeps is refused by `git::stage_generated`, which asks the index itself.
    for (rel, _) in &generated {
        let dir = rel.parent().unwrap_or(Path::new(""));
        if !dir.as_os_str().is_empty() && !assembly.survey.directories.contains(dir) {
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
    let mut outcome = IndexOutcome {
        files: Vec::new(),
        out_of_date: Vec::new(),
        command: manifest.command().to_string(),
        failure: None,
    };
    let mut stale = Vec::new();
    let mut listed = crate::commands::apply::Listed::default();
    for (rel, text) in generated {
        listed.generated.push(rel.clone());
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
    // One repair for every cause: a refusal of an entry's kind names the change to the index
    // that lifts it, and a failure of git carries git's reason, which names its own, as for a
    // held index lock. Git's reason may end with a period of its own. Nothing is staged then, so
    // the outcome holds the files already current alone.
    if let Some(e) = applied.failure {
        outcome.failure = Some(format!(
            "{}. Nothing was staged.\n       {STAGE_REPAIR}",
            e.trim_end().trim_end_matches('.')
        ));
        return Ok(outcome);
    }
    outcome
        .files
        .extend(applied.done.into_iter().filter_map(|done| match done {
            crate::commands::FixedFile::Regenerated(rel) => Some((rel, IndexState::Staged)),
            _ => None,
        }));
    // **A working copy out of date for the working tree is named.** No working-tree file is
    // written, per `design@check@index-staged-write`, so after an entry removed with `git rm` the
    // working copy still lists it, and a session that edits the register next works from it. The
    // copy is compared with what `index` would write for the working tree, not with what was
    // staged: in the partial commit this command serves, the working copy rightly differs from the
    // staged file. Where the working tree's model is incomplete, `index` itself would refuse, so
    // nothing is named. A copy that cannot be read is out of date.
    outcome.out_of_date = crate::commands::working_generated(manifest, checker, extensions)
        .unwrap_or_default()
        .into_iter()
        .filter(|(rel, text)| !crate::currency::is_current(&root.join(rel), text))
        .map(|(rel, _)| rel)
        .collect();
    Ok(outcome)
}

/// The generated files the tree git's index would commit needs, for `check --fix`, which compares
/// them with the working tree's.
///
/// `Ok(None)` in the three states where no staged tree is there to commit: an index holding an
/// unmerged path, a staged tree holding no manifest, and one that stops in phases 1 to 3. **Every other failure is an
/// error**, a git read or an extension that cannot prepare over the snapshot among them: the
/// comparison guards a partial commit against the generated files of the wrong tree, and a
/// comparison skipped in silence lets that commit through.
pub(in crate::commands) fn staged_generated(
    root: &Path,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Option<Vec<(PathBuf, String)>>, String> {
    let unmerged = crate::git::unmerged(root).map_err(|e| {
        Unloadable::git(format!("its unmerged paths could not be listed: {e}"))
            .refusal("the staged tree cannot be read")
    })?;
    if !unmerged.is_empty() {
        return Ok(None);
    }
    // A staged tree holding no manifest is no project: phase 1 has nothing to read, and a commit
    // of it carries no generated file to get wrong. `init` over a repository with staged changes
    // meets it, as does a manifest written and not yet staged.
    let listed = crate::git::snapshot_entries(root, crate::git::Source::Index).map_err(|e| {
        Unloadable::git(format!("its tree could not be listed: {e}"))
            .refusal("the staged tree cannot be read")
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
    .map_err(|e| e.refusal("the staged tree cannot be read"))?;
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
    .map_err(|r| {
        Unloadable::from(r).refusal("the staged tree's generated files cannot be computed")
    })
}

/// Why [`generated_files_of_commit`] gave no list of generated files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotGenerated {
    /// The commit's tree cannot have its generated files written, as every writer refuses it: its
    /// manifest is refused, its model stops in phases 1 to 3, an extension cannot prepare over
    /// it, or the assembled changelog may not be written over it. The reason, with its repair.
    Refused(String),
    /// git failed to read the commit's tree, with git's reason.
    Failed(String),
}

/// The generated files the tree of `commit`, a full commit id of the repository `root` lies in,
/// needs, each its path from `root`, the project's directory in that commit's tree, and its
/// bytes: each file an extension of the binary generates, prepared with `Purpose::Index`, one
/// index per file-register instance, and the assembled changelog where one is assembled, the one
/// list of `index`, `index --staged` and `check --fix`, per
/// `design@check@one-list-of-generated-files`.
///
/// The tree is read from git objects, as `commits` reads a commit's, with no checkout. A tree
/// holding no manifest is no project and needs none: the list is empty. `checker` is every
/// directory of the running binary's own source, as for every command.
///
/// # Errors
///
/// [`NotGenerated::Refused`] where any writer would refuse the tree, its model incomplete
/// included; [`NotGenerated::Failed`] where git fails to read it.
///
/// # Panics
///
/// Where a tree that passed the gate of phases 1 to 3 kept no snapshot, which the assembly of a
/// tree read from git objects never answers.
pub fn generated_files_of_commit(
    root: &Path,
    commit: &str,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Vec<(PathBuf, String)>, NotGenerated> {
    let source = Source::Commit(commit);
    let listed = crate::git::snapshot_entries(root, source).map_err(|e| {
        NotGenerated::Failed(format!(
            "the tree of commit {commit} could not be listed: {e}"
        ))
    })?;
    // A tree holding no manifest is no project, as for `staged_generated`: a commit of a branch
    // that adds the manifest later has no generated file to get wrong.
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
        // A git read that failed is git's to repair, and no fault of the tree; every other cause
        // is a tree the tip checker refuses, which no writer writes over.
        let refusal = e.refusal(&lead);
        if e.repair == GIT_REPAIR {
            NotGenerated::Failed(refusal)
        } else {
            NotGenerated::Refused(refusal)
        }
    })?;
    // **A writer refuses over an incomplete model**, as `index` does over the working tree.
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
        NotGenerated::Refused(
            Unloadable::from(r).refusal(&format!("{lead}'s generated files cannot be computed")),
        )
    })
}

/// Every generated file whose committed bytes a check compares against: each file an
/// extension generates, one index per file-register instance, and the assembled changelog where
/// one is assembled.
fn extra_generated(generated: &HashSet<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = generated.iter().cloned().collect();
    out.sort();
    out.dedup();
    out
}

// ---------------------------------------------------------------------------------------
// The commands

/// Every generated file, destination and bytes, over a model the writer gate has passed: each
/// extension's, then one index per file-register instance, then the assembled changelog where one
/// is assembled.
///
/// It refuses where an extension cannot prepare over the tree, and where the assembled changelog
/// may not be written over the tree `inputs` holds, by the one function of `model` the three
/// writers share, so no writer writes a byte of any generated file.
///
/// One function for `index`, `index --staged` and `check --fix`, so the three generate the same
/// files from one tree, per `design@check@one-list-of-generated-files`. `tree` is the tree each
/// extension is prepared over: the checkout, or the staged snapshot. Every generated file comes in
/// one call, so a flag choosing between them buys nothing and cannot be given an invalid
/// combination. `inputs` answers which instance directories are there, and an instance without one
/// contributes no index rather than having its home created here.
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
    generated.extend(crate::model::generated::file_register_indexes(
        model,
        manifest,
        inputs.present,
        inputs.directories,
    ));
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
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::link_file;

    /// A repository under the temporary directory, configured to commit, holding a manifest
    /// committed and, as intent-to-add, a file nothing commits, removed when dropped.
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

    /// The claim: a manifest the index holds only as intent-to-add is no manifest of the staged
    /// tree, since a commit would record none, and the refusal says so rather than reading the
    /// empty blob git names for it, naming the staging as its repair.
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
        assert_eq!(refused.why, format!("its tree holds no {MANIFEST_NAME}"));
        assert_eq!(refused.repair, "stage knowledge-architect.toml");
    }

    /// A repository under the temporary directory, configured to commit, with nothing in it,
    /// removed when dropped.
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

    /// The claim: a manifest the snapshot holds as a symbolic link or as a gitlink is told apart
    /// from an absent one, by its kind, and names replacing it with the file itself, in the index
    /// or by a history edit, never staging a file the index already lists. Mutations checked: the
    /// lookup of the link made to find nothing gives the index the absent arm's "stage
    /// knowledge-architect.toml"; the gitlink's arm named "a symbolic link" fails the last case.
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
        let head = crate::git::rev_parse(repo, "HEAD").expect("a commit");

        let staged = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("a linked manifest is refused");
        assert_eq!(
            staged.why,
            format!("its tree holds {MANIFEST_NAME} as a symbolic link")
        );
        assert_eq!(
            staged.repair,
            "replace the link with the manifest file itself, and stage it"
        );
        let committed = read_tree(repo, Source::Commit(&head), &[], &mut [])
            .err()
            .expect("a linked manifest is refused");
        assert!(
            committed.repair.starts_with(
                "where the range reaches back before the commit that replaces the link with the \
                 manifest file itself"
            ),
            "{}",
            committed.repair
        );

        run(&["rm", "-q", "--cached", MANIFEST_NAME]);
        let gitlink = format!("160000,{head},{MANIFEST_NAME}");
        run(&["update-index", "--add", "--cacheinfo", &gitlink]);
        let submodule = read_tree(repo, Source::Index, &[], &mut [])
            .err()
            .expect("a gitlink manifest is refused");
        assert_eq!(
            submodule.why,
            format!("its tree holds {MANIFEST_NAME} as a submodule")
        );
    }

    /// The claim: a manifest the index holds that does not parse names its correction, not its
    /// staging, which is done. Mutation checked: the index's arm of a refused manifest given the
    /// absent arm's "stage knowledge-architect.toml".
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
            refused
                .why
                .starts_with(&format!("its {MANIFEST_NAME} does not parse: ")),
            "{}",
            refused.why
        );
        assert_eq!(
            refused.repair,
            "correct knowledge-architect.toml as the reason says, and stage it"
        );
    }

    /// A repository holding a project whose tree passes the first three phases, committed, with
    /// HEAD's SHA and the loaded manifest. The repository is removed when its guard is dropped.
    fn committed_project(tag: &str) -> (tempfile::TempDir, String, Manifest) {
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
            ("docs/design.md", "# tiny: design\n\nNo decision.\n"),
            ("docs/goals.md", "# Goals: tiny\n\nNo goal.\n"),
            (
                "docs/principles.md",
                "# Principles: tiny\n\nNo principle.\n",
            ),
            ("docs/tripwires.md", "# Tripwires: tiny\n\nNone.\n"),
            ("docs/rejected.md", "# tiny: rejected designs\n\nNone.\n"),
            ("docs/open-issues/README.md", "# Open issues\n\nNone.\n"),
            ("docs/plans/README.md", "# Plans\n\nNone.\n"),
            ("docs/plans/specs/README.md", "# Specs\n\nNone.\n"),
            ("docs/plans/milestones/README.md", "# Milestones\n\nNone.\n"),
        ] {
            let path = repo.join(rel);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            std::fs::write(&path, text).expect("a file");
        }
        for args in [&["add", "-A"][..], &["commit", "-qm", "base"]] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        let head = crate::git::rev_parse(repo, "HEAD").expect("a commit");
        let manifest = Manifest::parse(
            repo,
            &std::fs::read_to_string(repo.join(MANIFEST_NAME)).expect("the manifest"),
        )
        .expect("a declaration");
        (scratch, head, manifest)
    }

    /// An extension that declares one generated file, `rel`, and prepares over a tree only where
    /// `prepares` says so.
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

    /// The extensions of one run, configured against `manifest` as a command configures them.
    fn configured(
        manifest: &mut Manifest,
        rel: &'static str,
        prepares: bool,
    ) -> Vec<Box<dyn Extension>> {
        let mut extensions: Vec<Box<dyn Extension>> = vec![Box::new(Generating { rel, prepares })];
        crate::extension::configure(manifest, &mut extensions);
        extensions
    }

    /// The claim: an extension that cannot prepare over a snapshot is refused with its reason and
    /// the extension's repair, at each site that prepares one: `check --staged`, `index --staged`,
    /// the staged side `check --fix` compares, and a commit of `commits`. Mutations checked, each
    /// failing its cases: `repair: crate::commands::EXTENSION_REPAIR.into(),` made `repair: GIT_REPAIR,` at the site
    /// in this file that prepares an extension for `check --staged` and `commits`, and
    /// `repair: EXTENSION_REPAIR,` made `repair: "",` at the site in `generated_list` that
    /// `index --staged` and the staged side of `check --fix` share.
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
        assert_eq!(refused.why, "the extension's own reason");
        assert_eq!(refused.repair, crate::commands::EXTENSION_REPAIR);
    }

    /// The claim, a regression guard: an extension's generated file outside the walk whose
    /// committed bytes are not UTF-8 is reported as a file that cannot be read, not as a missing
    /// one, though `committed` holds only the blobs that decode: `commit_tree` puts it in
    /// `generated_unreadable`, which tells the two apart.
    #[test]
    fn a_committed_generated_file_that_is_not_utf8_is_unreadable_and_not_missing() {
        let (scratch, _, mut manifest) = committed_project("generated-not-utf8");
        let repo = scratch.path();
        std::fs::write(repo.join("listing.md"), b"caf\xe9\n").expect("a file");
        for args in [&["add", "listing.md"][..], &["commit", "-qm", "listing"]] {
            crate::git::git(repo).args(args).output().expect("git");
        }
        let head = crate::git::rev_parse(repo, "HEAD").expect("a commit");
        let mut extensions = configured(&mut manifest, "listing.md", true);
        let tree = commit_tree(
            repo,
            Source::Commit(&head),
            &[],
            &mut extensions,
            Depth::Judged,
            Purpose::Commit,
        )
        .ok()
        .expect("the commit's tree loads");
        let on: Vec<&str> = tree
            .trouble
            .iter()
            .filter(|f| f.path().expect("a path") == Path::new("listing.md"))
            .map(|f| f.custom().expect("a custom").what.as_str())
            .collect();
        assert_eq!(on, vec!["the generated file cannot be read as UTF-8 text"]);
    }

    /// The claim: `index --staged` refuses a generated file whose directory the staged tree does
    /// not hold, naming both repairs: staging a file under that directory, or configuring the
    /// extension to write elsewhere. The refusal itself is tested by
    /// `index_staged_refuses_a_destination_whose_directory_is_not_staged` in
    /// `path@testing@tests/extension_api.rs`, which reads its statement alone. Mutation checked:
    /// "stage a file under that directory" made "create that directory".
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

    /// The generated files of `committed_project` with the extension `configured` gives it over
    /// `listing.md`, in the order a run reaches them; the project commits none of them.
    const GENERATED: [&str; 4] = [
        "listing.md",
        "docs/open-issues/index.md",
        "docs/plans/milestones/index.md",
        "docs/plans/specs/index.md",
    ];

    /// The claim: `index --staged` says in its outcome what it did with each generated file, the
    /// file staged and its working copy out of date on a first run, then the file already current,
    /// which is what its renderer prints. Mutation checked: `(rel, IndexState::Staged)` made
    /// `(rel, IndexState::Rewritten)` where `index_staged` extends its files; caught.
    #[test]
    fn index_staged_holds_what_it_did_in_its_outcome() {
        let (_scratch, _, mut manifest) = committed_project("index-staged-outcome");
        let mut extensions = configured(&mut manifest, "listing.md", true);
        let first = index_staged(&manifest, &[], &mut extensions).expect("the index runs");
        let each = |state| -> Vec<(PathBuf, IndexState)> {
            GENERATED
                .iter()
                .map(|rel| (PathBuf::from(rel), state))
                .collect()
        };
        assert_eq!(first.files, each(IndexState::Staged));
        let out_of_date: Vec<PathBuf> = GENERATED.iter().map(PathBuf::from).collect();
        assert_eq!(first.out_of_date, out_of_date);
        assert_eq!(first.failure, None);
        assert!(first.wrote());
        let second = index_staged(&manifest, &[], &mut extensions).expect("the index runs");
        assert_eq!(second.files, each(IndexState::Current));
        assert!(!second.wrote());
    }

    /// The claim: `check --fix` lists in its outcome each file it wrote, in order, beside the
    /// judgement of the final check, which is what its renderer prints. Mutation checked:
    /// `FixedFile::Regenerated(rel)` made `FixedFile::Installed(rel)` in `fix_then_check`; caught.
    #[test]
    fn check_fix_holds_the_files_it_wrote_and_its_judgement_in_its_outcome() {
        let (scratch, _, mut manifest) = committed_project("fix-outcome");
        let mut extensions = configured(&mut manifest, "listing.md", true);
        let outcome = crate::commands::check(
            &manifest,
            crate::commands::CheckMode::Fix,
            &[],
            &mut extensions,
        )
        .expect("the fix runs");
        let fixed: Vec<crate::commands::FixedFile> = GENERATED
            .iter()
            .map(|rel| crate::commands::FixedFile::Regenerated(PathBuf::from(rel)))
            .collect();
        assert_eq!(outcome.fixed, fixed);
        let judgement = outcome.judgement().expect("the final check ran");
        assert!(!judgement.failed(), "{:?}", judgement.report.findings);
        assert_eq!(
            std::fs::read_to_string(scratch.path().join("listing.md")).expect("the file"),
            "listing\n"
        );
    }

    /// The claim: a snapshot names a blob only for a path it holds; an intent-to-add entry, which
    /// git names with the empty blob, is not one.
    #[test]
    fn a_snapshot_names_no_blob_for_a_path_it_does_not_hold() {
        let scratch = repository_with_an_intent_to_add_entry("ita-object");
        let repo = scratch.path();
        let listing: Vec<PathBuf> = crate::git::snapshot_entries(repo, Source::Index)
            .expect("the snapshot")
            .into_iter()
            .map(|e| e.entry().rel)
            .collect();
        let snapshot = Snapshot::new(repo, Source::Index, listing, Default::default());
        assert!(snapshot.object_id(Path::new(MANIFEST_NAME)).is_some());
        assert!(!snapshot.holds(Path::new("ita.md")));
        assert_eq!(snapshot.object_id(Path::new("ita.md")), None);
    }

    /// The staged assembly refuses an index holding an unmerged path, naming each path once,
    /// before it reads anything else: a conflicted merge has no tree to commit.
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
        assert_eq!(refused.why, "the index holds unmerged paths: c.md, d.md");
        assert!(refused.repair.starts_with("resolve each conflict"));
    }
}
