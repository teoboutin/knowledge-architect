//! The commands of the checker as functions, for a binary or another program to call.
//!
//! A command prints nothing and returns what it did, per
//! `design@knowledge-architect@a-typed-command-returns-its-outcome`. [`render`] prints that once
//! and gives the exit code, with the meaning that `design@cli@exit-code-ladder` gives it. An `Err`
//! means that the command could not run and changed nothing. The caller prints it and exits with 2.
//!
//! Pass each function a manifest that [`crate::extension::configure`] has examined, even without an
//! extension. Otherwise [`check`] can pass although nobody reads one of its tables. Nothing enforces
//! this, per
//! `issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.
//!
//! `checker` holds the source directories of the libraries in the running binary, per
//! `design@check@checker-directories-are-compiled-in`.

use std::path::{Path, PathBuf};

pub mod output;

mod outcome;
pub use outcome::{
    CheckEnd, CheckOutcome, CommitCause, CommitVerdict, CommitsOutcome, FixedFile, IndexOutcome,
    IndexState, Judgement, ModelDump, Outcome,
};

pub(crate) mod apply;
mod render;
pub use render::render;

use crate::check::Report;
use crate::extension::{Extension, Prepared, Purpose, Tree};
use crate::model::changelog::Refused;
use crate::model::slashed;
use crate::Manifest;

pub(crate) mod history;
pub use history::{commits, generated_files_of_commit, NotGenerated};

mod migration;
pub use migration::{migrate_registers, RegisterMigration};

mod gathered;
pub use gathered::Gathered;

// See `design@check@a-foreign-build-is-refused`.
pub use crate::build_origin::{refuse_a_foreign_build, Library};

/// What `check` judges, and whether it writes first. One value, so that nobody can ask to fix the
/// staged tree, per `design@check@check-fix-flag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckMode {
    /// Judge the working tree.
    Working,
    /// Judge the tree that `git commit` would record now.
    Staged,
    /// Apply the safe fixes to the working tree, then judge it.
    Fix,
}

/// Which tree `generate` works on, and where it writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexMode {
    /// Generate from the working tree and write into it.
    Working,
    /// Generate from the tree Git's index would commit and write into the index. The working files
    /// stay as they are.
    Staged,
}

/// Run every check over one tree. Under [`CheckMode::Fix`], repair the generated files first.
///
/// # Errors
///
/// Returns the reason, with nothing written, when the project cannot be read, when Git fails or
/// when an extension cannot prepare. Under [`CheckMode::Staged`], also when the staged tree cannot
/// be loaded, as during a conflicted merge.
///
/// Once the first check of [`CheckMode::Fix`] has run, a failure is no `Err`. It is the outcome's
/// [`CheckEnd::Refused`] or [`CheckEnd::NotJudged`]. Look in [`CheckOutcome::fixed`] for what was
/// written before it.
pub fn check(
    manifest: &Manifest,
    mode: CheckMode,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<CheckOutcome, String> {
    match mode {
        CheckMode::Working => {
            check_working(manifest, checker, extensions).map(CheckOutcome::judged)
        }
        CheckMode::Staged => {
            history::check_staged(manifest, checker, extensions).map(CheckOutcome::judged)
        }
        CheckMode::Fix => fix_then_check(manifest, checker, extensions),
    }
}

/// The command `generate`. Write every generated file that is out of date, and say what became of
/// each.
///
/// A sentence that somebody added to a generated file is lost. So is a stray file in the directory
/// of the handbook or of its agent definitions, even one that Git has never tracked. Run `check`
/// first to see what would change. See `design@check@index-takes-no-dry-run`.
///
/// A write that fails, in the working tree or in the index, is the outcome's
/// [`failure`](IndexOutcome::failure), beside the files already written.
///
/// # Errors
///
/// Returns the reason, with nothing written, when the project cannot be read, when phases 1 to 3
/// find it incomplete, when a file cannot be generated or when a destination is refused. Under
/// [`IndexMode::Staged`], also when the staged tree cannot be loaded.
pub fn index(
    manifest: &Manifest,
    mode: IndexMode,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<IndexOutcome, String> {
    match mode {
        IndexMode::Working => index_working(manifest, checker, extensions),
        IndexMode::Staged => history::index_staged(manifest, checker, extensions),
    }
}

/// What a run reads from the working tree, for a project that has passed phases 1 to 3.
///
/// Call this before writing a generated file. Over an incomplete model the file could lose entries
/// for good, per `design@check@a-writer-refuses-over-an-incomplete-model`.
///
/// # Errors
///
/// Returns the reason when Git or the file system refuses a read, or when phases 1 to 3 stop. The
/// message then names the phase and the command that reports the findings.
pub fn complete_working_tree(
    manifest: &Manifest,
    model: &crate::Model,
) -> Result<Gathered, String> {
    let (tree, _) = crate::model::foundation::complete_working_tree(manifest, model)?;
    Ok(Gathered::beside(tree, manifest, model))
}

/// Refuse a project whose `[project] checker-version` does not accept this binary, per
/// `design@check@installed-binary-version-check`.
///
/// The commands do not compare the version themselves. `Embedding::dispatch` in `cli` calls this
/// before a command that needs a manifest. A program with commands of its own calls it after
/// [`refuse_a_foreign_build`].
///
/// | Value | Accepted when |
/// | --- | --- |
/// | a version | It is the version of this library, whatever binary links it. |
/// | `"fixture"` | The project lies inside this library's directory or one of `checker_dirs`, and is not that directory itself. |
/// | `"self"` | This library's directory lies in the project or is the project, and the project's Git tracks its `Cargo.toml`. |
///
/// # Errors
///
/// Returns the reason and the repair when the value is missing, malformed or not accepted.
pub fn refuse_another_version(manifest: &Manifest, checker_dirs: &[&Path]) -> Result<(), String> {
    let root = manifest.root().to_path_buf();
    refuse_another_version_built_at(
        manifest,
        &crate::component_dir(),
        crate::CHECKER_VERSION,
        checker_dirs,
        // No test reaches this closure. A sandbox of the tests never contains the directory this
        // library was compiled from. `git_tracks` has a test of its own.
        &|rel: &Path| git_tracks(&root, rel),
    )
}

/// Whether the Git of the project at `root` tracks `rel`. A failure of Git gives no, so the refusal
/// stands.
fn git_tracks(root: &Path, rel: &Path) -> bool {
    crate::git::git(root)
        .args(["ls-files", "--"])
        .args([rel])
        .output()
        .is_ok_and(|out| !out.is_empty())
}

/// The same, with everything a test needs to choose as a parameter.
fn refuse_another_version_built_at(
    manifest: &Manifest,
    own: &Path,
    version: &str,
    checker_dirs: &[&Path],
    tracked: &dyn Fn(&Path) -> bool,
) -> Result<(), String> {
    use crate::model::declared::Pin;
    let repair = "set [project] checker-version to the version of the checker the project runs";
    let Some(pin) = manifest.pin() else {
        // `Manifest::parse` leaves the pin out only when it records a complaint about it.
        let complaint = manifest
            .pin_complaint()
            .expect("a manifest with no pin holds the complaint about its key");
        let (what, action) = complaint.texts(&crate::model::RenderContext {
            command: manifest.command().to_string(),
            judged: crate::model::Judged::WorkingTree,
        });
        return Err(format!("{what}\n       {action}"));
    };
    let root = manifest.root();
    match pin {
        Pin::Version(pinned) if pinned == version => Ok(()),
        Pin::Version(pinned) => Err(crate::model::declared::another_version(
            version,
            pinned,
            manifest.command(),
        )),
        Pin::Fixture if is_a_library_fixture(root, own, checker_dirs) => Ok(()),
        // Someone reads this in a test project whose library the binary does not link, or in an
        // ordinary project. Each needs its own repair, per `design@check@checked-sentinel-values`.
        Pin::Fixture => Err(format!(
            "\"fixture\" is only valid for a mock project inside a library this binary links\n       \
             in a mock project of a library: run a binary built with that library; in any other \
             project, {repair}"
        )),
        Pin::OwnBuild if is_its_own_build(root, own, tracked) => Ok(()),
        // The checker's own repository gets here with a binary from elsewhere, such as an installed
        // one, or while Git does not track the `Cargo.toml` yet. Any other project needs a version.
        Pin::OwnBuild => Err(format!(
            "\"self\" is only valid where the checker is built from this tree\n       in the \
             tree the checker is built from: track the `check` crate's Cargo.toml, and run the \
             checker built from this tree; in any other project, {repair}"
        )),
    }
}

/// The path with its links resolved, or as written if that fails.
fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Whether the project is a test project inside a library that the binary links.
///
/// A library's own directory does not count. An extension's crate can be the root of a real
/// project, which could otherwise write `"fixture"` and skip the comparison.
fn is_a_library_fixture(root: &Path, own: &Path, checker_dirs: &[&Path]) -> bool {
    let root = canonical(root);
    std::iter::once(own)
        .chain(checker_dirs.iter().copied())
        .map(canonical)
        .any(|dir| root != dir && root.starts_with(&dir))
}

/// Whether the checker is built from this project.
///
/// Ask Git too. A project can keep Cargo's downloads in one of its own directories, and a checker
/// compiled there also lies inside the project.
fn is_its_own_build(root: &Path, own: &Path, tracked: &dyn Fn(&Path) -> bool) -> bool {
    let (root, own) = (canonical(root), canonical(own));
    match own.strip_prefix(&root) {
        Ok(rel) => tracked(&rel.join("Cargo.toml")),
        Err(_) => false,
    }
}

/// Show what the model read, with one observation on each line. This helps when a check seems not
/// to see something.
///
/// # Errors
///
/// Returns the reason when the project's root or Git's listing cannot be read. A file that cannot
/// be read is no error, since the model keeps it with the reason.
pub fn model(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<ModelDump, String> {
    let model = crate::Model::build(manifest, checker)
        .map_err(|e| format!("cannot read the project: {e}"))?;
    let extra: Vec<crate::model::table::DumpRow> =
        extensions.iter().flat_map(|e| e.dump(&model)).collect();
    Ok(ModelDump {
        dump: model.canonical_with(&extra),
        documents: model.documents().len(),
    })
}

/// The extension's reason names what it needs.
const EXTENSION_REPAIR: &str = "repair what the extension's reason names, and run again";

/// The error of a command that refuses to write. The second line is indented to stand under the
/// `error: ` that the caller prints.
fn refused_text(refused: &Refused) -> String {
    format!("{}\n       {}", refused.why, refused.repair)
}

fn check_working(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<Judgement, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let gathered = Gathered::over(manifest, &model)?;
    let report = full_check(manifest, &model, &gathered, extensions)?;
    Ok(judgement(report, &model, None, working_tree(manifest)))
}

/// Every phase over one model of the working tree, with the checks of the extensions.
fn full_check(
    manifest: &Manifest,
    model: &crate::Model,
    gathered: &Gathered,
    extensions: &mut [Box<dyn Extension>],
) -> Result<Report, String> {
    let inputs = gathered.inputs();
    if let Err(stop) = crate::check::foundation(model, manifest, &inputs) {
        return Ok(Report::stopped(stop, model));
    }

    // Prepare only now. It can be slow or need the network, and a run that stopped needs none of
    // it.
    let mut prepared: Vec<(&'static [&'static str], Box<dyn Prepared>)> = Vec::new();
    for extension in extensions.iter_mut() {
        let p = extension
            .prepare(
                manifest,
                model,
                Tree::Checkout(manifest.root()),
                Purpose::Check,
            )
            .map_err(|why| {
                refused_text(&Refused {
                    why,
                    repair: EXTENSION_REPAIR.to_string(),
                })
            })?;
        prepared.push((extension.checks(), p));
    }
    let with: Vec<(&[&'static str], &dyn Prepared)> =
        prepared.iter().map(|(c, p)| (*c, p.as_ref())).collect();
    Ok(crate::check::run_with(model, manifest, &inputs, &with))
}

pub(super) fn judgement(
    report: Report,
    model: &crate::Model,
    tree: Option<&'static str>,
    context: crate::model::RenderContext,
) -> Judgement {
    let untracked = untracked_files(&report.findings, model.untracked());
    Judgement {
        report,
        untracked,
        tree,
        context,
    }
}

fn working_tree(manifest: &Manifest) -> crate::model::RenderContext {
    crate::model::RenderContext {
        command: manifest.command().to_string(),
        judged: crate::model::Judged::WorkingTree,
    }
}

/// `check --fix`: check, write the repairs that the findings carry, then check again and report
/// that.
///
/// Everything that can refuse comes before the first write, per
/// `design@check@fixes-after-a-full-check`. Keep a new refusal above `apply`. Which repairs are
/// admitted is in `design@check@fix-scope`.
fn fix_then_check(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<CheckOutcome, String> {
    if !manifest.complaints().is_empty() {
        return check_working(manifest, checker, extensions).map(CheckOutcome::judged);
    }
    let refused = |e: String| {
        Ok(CheckOutcome {
            fixed: Vec::new(),
            end: CheckEnd::Refused(e),
        })
    };

    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    let gathered = Gathered::over(manifest, &model)?;
    let report = full_check(manifest, &model, &gathered, extensions)?;
    // Write nothing over an incomplete model. The report says what stopped the run.
    if report.phase != crate::model::foundation::Phase::Content {
        return Ok(CheckOutcome::judged(judgement(
            report,
            &model,
            None,
            working_tree(manifest),
        )));
    }
    let fixes: Vec<&crate::model::Fix> = report.findings.iter().filter_map(|f| f.fix()).collect();

    let generated = match history::generated_list(
        manifest,
        &model,
        &gathered.inputs(),
        Tree::Checkout(manifest.root()),
        extensions,
    ) {
        Ok(generated) => generated,
        Err(e) => return refused(refused_text(&e)),
    };
    // Staged with a partial commit, files written from the working tree would make a commit that
    // fails its own check. Refuse that, and refuse too when the staged side cannot be computed, per
    // `design@check@fix-refusal-mixed-state`.
    let staged_differs = match crate::git::index_differs_from_head(manifest.root()) {
        Ok(differs) => differs,
        Err(e) => return refused(e.to_string()),
    };
    // Compare only the files this run would write. A file that is already current was written by
    // somebody else. Refusing over it would leave the user stuck, since `generate`, one of the two
    // repairs offered, would find nothing to do. If this run would write no generated file, do not
    // compute the staged side at all. It can fail, as over a staged changelog whose repair is not
    // staged yet, and that must not refuse a run that would do no harm.
    let listed = apply::Listed::new(manifest, &gathered.inputs(), &generated);
    let written_here: Vec<&Path> = fixes
        .iter()
        .map(|fix| fix.path())
        .filter(|path| {
            generated.iter().any(|(rel, _)| rel == path) || listed.retired.iter().any(|r| r == path)
        })
        .collect();
    if staged_differs && !written_here.is_empty() {
        let staged = match history::staged_generated(manifest.root(), checker, extensions) {
            Ok(staged) => staged,
            Err(e) => {
                return refused(format!(
                    "the generated files of the staged tree cannot be computed, so a partial \
                     commit cannot be told apart, and no generated file was written: {e}\n  \
                     → where the working tree already holds the repair: stage it, and run again"
                ))
            }
        };
        configure_again(manifest, extensions);
        if let Some(staged) = staged {
            let differing: Vec<String> = differing_paths(&generated, &staged)
                .into_iter()
                .filter(|path| written_here.contains(&path.as_path()))
                .map(|rel| crate::model::escaped(&slashed(&rel)))
                .collect();
            if !differing.is_empty() {
                let command = manifest.command();
                return refused(format!(
                    "these generated files would differ between the working tree and the staged \
                     tree: {}\n  → to commit the staged changes: {command} generate --staged, then \
                     {command} check --staged\n  → to fix the working tree as a whole: {command} \
                     generate",
                    differing.join(", ")
                ));
            }
        }
    }
    if let Err((what, repair)) = check_destinations(manifest, &generated) {
        return refused(format!("{what}\n       {repair}"));
    }
    if fixes.is_empty() {
        return Ok(CheckOutcome::judged(judgement(
            report,
            &model,
            None,
            working_tree(manifest),
        )));
    }

    let applied = match apply::apply(
        manifest.root(),
        &fixes,
        &listed,
        apply::Destination::WorkingTree,
    ) {
        Ok(applied) => applied,
        Err(e) => return refused(e),
    };
    if let Some(e) = applied.failure {
        return Ok(CheckOutcome {
            fixed: applied.done,
            end: CheckEnd::Refused(e),
        });
    }
    // This check can fail to run too. Files have been written by now, so do not return an `Err`,
    // which promises that nothing changed.
    let end = match check_working(manifest, checker, extensions) {
        Ok(judgement) => CheckEnd::Judged(Box::new(judgement)),
        Err(e) => CheckEnd::NotJudged(e),
    };
    Ok(CheckOutcome {
        fixed: applied.done,
        end,
    })
}

/// Let the extensions read the tables of `manifest` again, after they read those of the staged one.
/// The two can differ, and an extension keeps what it read last.
pub(super) fn configure_again(manifest: &Manifest, extensions: &mut [Box<dyn Extension>]) {
    crate::extension::configure(&mut manifest.clone(), extensions);
}

/// The generated files that the working tree needs, or `None` if they cannot be computed.
pub(super) fn working_generated(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Option<Vec<(PathBuf, String)>> {
    let model = crate::Model::build(manifest, checker).ok()?;
    let gathered = Gathered::over(manifest, &model).ok()?;
    crate::check::foundation(&model, manifest, &gathered.inputs()).ok()?;
    history::generated_list(
        manifest,
        &model,
        &gathered.inputs(),
        Tree::Checkout(manifest.root()),
        extensions,
    )
    .ok()
}

fn index_working(
    manifest: &Manifest,
    checker: &[&Path],
    extensions: &mut [Box<dyn Extension>],
) -> Result<IndexOutcome, String> {
    let model = crate::Model::build(manifest, checker).map_err(|e| e.to_string())?;
    // Do this before the extensions generate anything. A file that one of them needs and that is
    // missing is then reported by its path, and not as an error of the extension.
    let gathered = complete_working_tree(manifest, &model)?;
    let generated = history::generated_list(
        manifest,
        &model,
        &gathered.inputs(),
        Tree::Checkout(manifest.root()),
        extensions,
    )
    .map_err(|r| refused_text(&r))?;
    check_destinations(manifest, &generated)
        .map_err(|(what, repair)| format!("{what} Nothing was written.\n       {repair}"))?;

    // Compare exact bytes here. The checks ignore line endings, but a command asked to write must
    // not, per `design@check@generated-text-compared-without-line-endings`.
    let mut fixes: Vec<crate::model::Fix> = generated
        .iter()
        .filter(|(rel, text)| {
            std::fs::read_to_string(manifest.root().join(rel))
                .ok()
                .as_deref()
                != Some(text.as_str())
        })
        .map(|(rel, text)| crate::model::Fix::Write {
            path: rel.clone(),
            text: text.clone(),
        })
        .collect();
    let listed = apply::Listed::new(manifest, &gathered.inputs(), &generated);
    fixes.extend(
        listed
            .retired
            .iter()
            .map(|path| crate::model::Fix::Remove { path: path.clone() }),
    );
    let applied = apply::apply(
        manifest.root(),
        &fixes.iter().collect::<Vec<_>>(),
        &listed,
        apply::Destination::WorkingTree,
    )?;
    // Return what was written even after a failure. An `Err` would tell the caller that the tree is
    // untouched. The files are listed up to the one that could not be written.
    let mut outcome = IndexOutcome {
        files: Vec::new(),
        out_of_date: Vec::new(),
        long_instructions: crate::check::long_instructions(
            manifest,
            generated.iter().map(|(rel, text)| (rel, text)),
        ),
        command: manifest.command().to_string(),
        failure: applied.failure,
    };
    for (rel, _) in listed.generated {
        if fixes.iter().all(|fix| fix.path() != rel) {
            outcome.files.push((rel, IndexState::Current));
        } else if applied.done.contains(&FixedFile::Regenerated(rel.clone())) {
            outcome.files.push((rel, IndexState::Rewritten));
        } else {
            break;
        }
    }
    for done in applied.done {
        if let FixedFile::Retired(path) = done {
            outcome.files.push((path, IndexState::Retired));
        }
    }
    Ok(outcome)
}

/// The paths whose texts differ between two lists, and those that only one of them holds.
///
/// Line endings do not count. A text built from a document's own lines has CRLF in a working tree
/// that Git converted, and LF in the index.
fn differing_paths(working: &[(PathBuf, String)], staged: &[(PathBuf, String)]) -> Vec<PathBuf> {
    let working: std::collections::BTreeMap<_, _> = working.iter().cloned().collect();
    let staged: std::collections::BTreeMap<_, _> = staged.iter().cloned().collect();
    let mut paths: std::collections::BTreeSet<&PathBuf> = working.keys().collect();
    paths.extend(staged.keys());
    paths
        .into_iter()
        .filter(|rel| match (working.get(*rel), staged.get(*rel)) {
            (Some(working), Some(staged)) => !crate::currency::current(working, staged),
            (working, staged) => working != staged,
        })
        .cloned()
        .collect()
}

/// Refuse every destination that cannot be written, before any is written.
///
/// The error is the statement and the repair. The caller adds whether anything was written. A
/// missing directory of the handbook is created later. An extension's or the changelog's is more
/// likely a misspelling, per `design@check@index-takes-no-dry-run`.
fn check_destinations(
    manifest: &Manifest,
    generated: &[(PathBuf, String)],
) -> Result<(), (String, &'static str)> {
    for (rel, _) in generated {
        let path = manifest.root().join(rel);
        let dir = path.parent().ok_or_else(|| {
            (
                format!("{} has no parent directory", path.display()),
                "name the generated file by a path under the project's root",
            )
        })?;
        if !dir.is_dir() && !apply::owned(manifest, rel) {
            return Err((
                format!(
                    "{}: the directory this file is generated into is not there.",
                    dir.display()
                ),
                "create that directory, or give the file a path in a directory the tree holds: by \
                 the configuration of the extension that generates it, or by `[changelog] \
                 assembled` for the assembled changelog",
            ));
        }
        // Writing would follow the link and change a file that nobody generates. `apply` refuses
        // links too, also in the directories above, but names no repair.
        if std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err((
                format!(
                    "{}: this generated file is a symlink, and writing would follow it.",
                    path.display()
                ),
                "remove the symlink, and run again: the run writes a regular file in its place",
            ));
        }
    }
    // The check reads what Git lists. It would call an ignored page missing and send the reader to
    // `generate`, which would find it on disk and up to date. Projects that ignore all of `.claude/`
    // meet this. Another ignored file is read from disk and passes here, so it is left alone.
    refuse_ignored(
        manifest.root(),
        generated
            .iter()
            .map(|(rel, _)| rel.as_path())
            .filter(|rel| apply::owned(manifest, rel)),
    )
}

/// Refuse a generated file that Git ignores.
pub(in crate::commands) fn refuse_ignored<'a>(
    root: &Path,
    generated: impl Iterator<Item = &'a Path>,
) -> Result<(), (String, &'static str)> {
    const REPAIR: &str =
        "change the ignore rule so that Git sees the file, stage it if you commit the \
                          generated files, and run again. Git cannot \
                          look inside an ignored directory: for one such as `.claude/`, write \
                          `.claude/*` followed by `!.claude/agents/`";
    let asked: Vec<String> = generated
        .map(|rel| crate::git::ignore_query(rel, false))
        .collect();
    // Not by exact case, since the listing that lacks the page follows this clone's setting too.
    let ignored = crate::git::ignored(root, &asked)
        .map_err(|e| (e.to_string(), "repair what Git reports, and run again"))?;
    match asked.iter().find(|path| ignored.contains(*path)) {
        Some(path) => Err((
            format!("{path}: Git ignores this generated file, so no check can read it."),
            REPAIR,
        )),
        None => Ok(()),
    }
}

/// The files with findings that Git does not track. The manifest is left out, since the note
/// advises to move or ignore such a file.
fn untracked_files(
    findings: &[crate::Finding],
    untracked: &std::collections::HashSet<PathBuf>,
) -> std::collections::BTreeSet<PathBuf> {
    findings
        .iter()
        .filter_map(crate::Finding::path)
        .filter(|file| untracked.contains(*file))
        .filter(|file| *file != Path::new(crate::MANIFEST_NAME))
        .map(Path::to_path_buf)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{is_a_library_fixture, is_its_own_build, refuse_another_version_built_at};
    use crate::links::{link_dir, link_file};

    /// A partial commit is refused over these paths. A file that only one tree generates has to
    /// count, and a difference in line endings must not.
    #[test]
    fn a_generated_path_in_one_list_alone_differs() {
        let file = |rel: &str, text: &str| (PathBuf::from(rel), text.to_string());
        let working = [
            file("a.md", "1"),
            file("b.md", "1"),
            file("c.md", "1"),
            file("e.md", "1\r\n"),
        ];
        let staged = [
            file("a.md", "1"),
            file("b.md", "2"),
            file("d.md", "1"),
            file("e.md", "1\n"),
        ];
        assert_eq!(
            super::differing_paths(&working, &staged),
            ["b.md", "c.md", "d.md"].map(PathBuf::from)
        );
        assert!(super::differing_paths(&working, &working).is_empty());
    }

    use crate::Manifest;
    use std::path::{Path, PathBuf};

    /// A fresh directory under the system's temporary directory, removed when dropped.
    struct Scratch(tempfile::TempDir);

    impl Scratch {
        fn new(tag: &str) -> Self {
            Scratch(
                tempfile::TempDir::with_prefix(format!("klarch-pin-{tag}-"))
                    .expect("a scratch directory"),
            )
        }

        fn path(&self, rel: &str) -> PathBuf {
            self.0.path().join(rel)
        }

        fn dir(&self, rel: &str) -> PathBuf {
            let dir = self.path(rel);
            std::fs::create_dir_all(&dir).expect("a directory");
            dir
        }
    }

    /// A project can hold a registry's copy of the checker that Git does not track. Being on disk
    /// is not enough.
    #[test]
    fn git_tracks_answers_by_the_listing_and_not_by_the_disk() {
        let scratch = Scratch::new("tracks");
        let tree = scratch.dir("tree");
        let run = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .args(args)
                .current_dir(&tree)
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        };
        run(&["init", "-q"]);
        std::fs::write(tree.join("tracked.toml"), "[package]\n").expect("a file");
        std::fs::write(tree.join("untracked.toml"), "[package]\n").expect("a file");
        run(&["add", "tracked.toml"]);
        assert!(super::git_tracks(&tree, Path::new("tracked.toml")));
        assert!(!super::git_tracks(&tree, Path::new("untracked.toml")));
    }

    /// A manifest rooted at `root` whose key holds `value`.
    fn pinned_at(root: &Path, value: &str) -> Manifest {
        let text = format!(
            "[project]\nhandbook = 'v1'\nchecker-version = \"{value}\"\nname = \"p\"\ncomponents = []\n\n\
             [walk]\nskip-dirs = []\nskip-files = []\n"
        );
        Manifest::parse(root, &text).expect("a declaration")
    }

    /// Two answers for whether Git tracks a path.
    fn always(_: &Path) -> bool {
        true
    }
    fn never(_: &Path) -> bool {
        false
    }

    /// An ordinary project must not get past the version comparison by writing one of the two
    /// words. The registry here stands for a published checker, outside the project or untracked
    /// inside it.
    #[test]
    fn the_sentinels_hold_by_where_the_library_and_the_project_lie() {
        let scratch = Scratch::new("predicates");
        let tree = scratch.dir("tree");
        let own_inside = scratch.dir("tree/crates/check");
        let mock = scratch.dir("tree/crates/check/tests/projects/m");
        let registry = scratch.dir("registry/knowledge-architect-0.2.0");
        let extension = scratch.dir("ext/crates/rules");
        let ext_mock = scratch.dir("ext/crates/rules/tests/projects/m");

        assert!(is_a_library_fixture(&mock, &own_inside, &[]));
        assert!(is_a_library_fixture(
            &ext_mock,
            &registry,
            &[extension.as_path()]
        ));
        assert!(
            !is_a_library_fixture(&own_inside, &own_inside, &[]),
            "a library is no mock of itself"
        );
        assert!(
            !is_a_library_fixture(&extension, &registry, &[extension.as_path()]),
            "an extension crate at the root"
        );
        assert!(!is_a_library_fixture(&tree, &own_inside, &[]));
        assert!(!is_a_library_fixture(&tree, &registry, &[]));
        assert!(!is_a_library_fixture(&ext_mock, &registry, &[]));

        assert!(is_its_own_build(&tree, &own_inside, &always));
        assert!(
            is_its_own_build(&own_inside, &own_inside, &always),
            "equal is inside"
        );
        assert!(
            !is_its_own_build(&tree, &own_inside, &never),
            "an untracked library is a registry's"
        );
        assert!(!is_its_own_build(&tree, &registry, &always));
        assert!(!is_its_own_build(&mock, &own_inside, &always));
        let asked = std::cell::RefCell::new(Vec::new());
        let recording = |rel: &Path| {
            asked.borrow_mut().push(rel.to_path_buf());
            true
        };
        assert!(is_its_own_build(&tree, &own_inside, &recording));
        assert_eq!(
            *asked.borrow(),
            vec![PathBuf::from("crates/check/Cargo.toml")]
        );
    }

    /// The same directory can be reached through a link. The words must hold there as well,
    /// whichever of the three paths is the link.
    #[test]
    fn the_sentinels_read_paths_as_they_resolve() {
        let scratch = Scratch::new("symlink");
        let tree = scratch.dir("tree");
        let own = scratch.dir("tree/crates/check");
        let mock = scratch.dir("tree/crates/check/tests/projects/m");
        let link = scratch.path("link-to-mock");
        link_dir(&mock, &link);
        assert!(is_a_library_fixture(&link, &own, &[]));
        let own_link = scratch.path("link-to-check");
        link_dir(&own, &own_link);
        let registry = scratch.dir("registry/knowledge-architect-0.2.0");
        assert!(is_a_library_fixture(&mock, &own_link, &[]));
        assert!(is_a_library_fixture(
            &mock,
            &registry,
            &[own_link.as_path()]
        ));
        let tree_link = scratch.path("link-to-tree");
        link_dir(&tree, &tree_link);
        assert!(is_its_own_build(&tree, &own_link, &always));
        assert!(is_its_own_build(&tree_link, &own, &always));
    }

    /// Each refusal has to give the repair for its own case. A pin newer than the binary may name a
    /// version that was never released, so that text says what to do then.
    #[test]
    fn the_refusal_follows_the_mapping_table() {
        let scratch = Scratch::new("refusal");
        let tree = scratch.dir("tree");
        let own_inside = scratch.dir("tree/crates/check");
        let mock = scratch.dir("tree/crates/check/tests/projects/m");
        let registry = scratch.dir("registry/knowledge-architect-0.2.0");
        let refuse = |root: &Path, value: &str, own: &Path| {
            refuse_another_version_built_at(&pinned_at(root, value), own, "0.2.0", &[], &always)
        };
        let err = |r: Result<(), String>| r.expect_err("a refusal");

        assert_eq!(refuse(&tree, "0.2.0", &registry), Ok(()));
        let older = err(refuse(&tree, "0.3.0", &registry));
        assert!(older.starts_with(
            "this binary runs knowledge-architect 0.2.0, older than the 0.3.0 the manifest pins"
        ));
        assert!(
            older.contains(
                "run or build knowledge-architect 0.3.0, the version the manifest pins; where no \
                 release carries 0.3.0, set [project] checker-version to the version the project \
                 runs"
            ),
            "{older}"
        );
        let newer = err(refuse(&tree, "0.1.9", &registry));
        assert!(newer.starts_with(
            "this binary runs knowledge-architect 0.2.0, newer than the 0.1.9 the manifest pins"
        ));
        assert!(
            newer.contains("move the pin") && newer.contains("from 0.1.9 to 0.2.0"),
            "{newer}"
        );
        // The repair has an order. The new version has to be pinned and fetched before the command
        // can print its migration notes, and the user has to read them.
        let declared = Manifest::parse(
            &tree,
            "[project]\nhandbook = 'v1'\nchecker-version = \"0.1.9\"\nname = \"p\"\ncomponents = []\n\
             command = \"cargo klarch\"\n\n[walk]\nskip-dirs = []\nskip-files = []\n",
        )
        .expect("a declaration");
        let named = err(refuse_another_version_built_at(
            &declared,
            &registry,
            "0.2.0",
            &[],
            &always,
        ));
        let at = |what: &str| {
            named
                .find(what)
                .unwrap_or_else(|| panic!("{what}: {named}"))
        };
        let (pin, fetch, run) = (
            at("set [project] checker-version = \"0.2.0\""),
            at("run `cargo fetch`"),
            at("run `cargo klarch changelog knowledge-architect --from 0.1.9`"),
        );
        assert!(pin < fetch && fetch < run, "{named}");
        let versions =
            at("and the versions of the checker's crates the maintenance crate depends on");
        assert!(pin < versions && versions < fetch, "{named}");
        let read = at("and read what it prints, each version's Migration entries above all");
        assert!(run < read, "{named}");
        assert!(!named.contains("no Rust"), "{named}");
        assert!(
            newer.contains("`klarch changelog knowledge-architect --from 0.1.9`"),
            "the default command: {newer}"
        );
        assert!(
            err(refuse(&tree, "0.10.0", &registry)).contains("older than"),
            "compared as integers"
        );
        assert_eq!(refuse(&mock, "fixture", &own_inside), Ok(()));
        let fixture = err(refuse(&tree, "fixture", &registry));
        assert!(fixture.starts_with(
            "\"fixture\" is only valid for a mock project inside a library this binary links"
        ));
        assert!(
            fixture
                .contains("in a mock project of a library: run a binary built with that library"),
            "{fixture}"
        );
        assert_eq!(refuse(&tree, "self", &own_inside), Ok(()));
        let own = err(refuse(&tree, "self", &registry));
        assert!(own.starts_with("\"self\" is only valid where the checker is built from this tree"));
        assert!(
            own.contains(
                "in the tree the checker is built from: track the `check` crate's Cargo.toml, and \
                 run the checker built from this tree; in any other project"
            ),
            "{own}"
        );
        assert!(
            err(refuse(&mock, "self", &own_inside)).starts_with("\"self\""),
            "a mock is no own build"
        );

        let bad = "[project]\nhandbook = 'v1'\nchecker-version = \"latest\"\nname = \"p\"\ncomponents = []\n\n\
                   [walk]\nskip-dirs = []\nskip-files = []\n";
        let malformed = Manifest::parse(&tree, bad).expect("a declaration");
        assert!(err(refuse_another_version_built_at(
            &malformed,
            &own_inside,
            "0.2.0",
            &[],
            &always
        ))
        .starts_with("[project] checker-version \"latest\" is not a version"));
        let text =
            "[project]\nhandbook = 'v1'\nname = \"p\"\ncomponents = []\n\n[walk]\nskip-dirs = []\nskip-files = []\n";
        let absent = Manifest::parse(&tree, text).expect("a declaration");
        assert!(err(refuse_another_version_built_at(
            &absent,
            &own_inside,
            "0.2.0",
            &[],
            &always
        ))
        .starts_with("[project] checker-version is absent"));
    }

    /// The two refusals need different repairs. For a link the user has to remove it first, since
    /// running again changes nothing.
    #[test]
    fn a_refused_destination_names_the_repair_of_its_cause() {
        let scratch = Scratch::new("destinations");
        let tree = scratch.dir("tree");
        let manifest = pinned_at(&tree, "0.2.0");
        let file = |rel: &str| (PathBuf::from(rel), String::new());

        let (what, repair) = super::check_destinations(&manifest, &[file("nowhere/listing.md")])
            .expect_err("a missing directory is refused");
        assert!(
            what.ends_with("the directory this file is generated into is not there."),
            "{what}"
        );
        assert_eq!(
            repair,
            "create that directory, or give the file a path in a directory the tree holds: by \
             the configuration of the extension that generates it, or by `[changelog] \
             assembled` for the assembled changelog"
        );

        std::fs::write(tree.join("target.md"), "kept\n").expect("a file");
        link_file("target.md", tree.join("listing.md"));
        let (what, repair) = super::check_destinations(&manifest, &[file("listing.md")])
            .expect_err("a symlink is refused");
        assert!(
            what.ends_with("this generated file is a symlink, and writing would follow it."),
            "{what}"
        );
        assert_eq!(
            repair,
            "remove the symlink, and run again: the run writes a regular file in its place"
        );
    }

    /// A development build such as `0.3.0-dev` cannot be ordered against a pin. Do not advise to
    /// pin it, since the manifest refuses such a version.
    #[test]
    fn a_binary_version_that_is_not_three_integers_refuses_with_the_neutral_wording() {
        let scratch = Scratch::new("neutral");
        let tree = scratch.dir("tree");
        let registry = scratch.dir("registry");
        let r = refuse_another_version_built_at(
            &pinned_at(&tree, "0.2.0"),
            &registry,
            "0.3.0-dev",
            &[],
            &always,
        );
        let refusal = r.expect_err("a refusal");
        assert!(
            refusal.contains("another version than the 0.2.0"),
            "{refusal}"
        );
        assert!(
            refusal.contains("run or build knowledge-architect 0.2.0"),
            "{refusal}"
        );
        assert!(!refusal.contains("move the pin"), "{refusal}");
    }
}
