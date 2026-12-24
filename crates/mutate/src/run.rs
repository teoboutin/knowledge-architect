//! The two modes: `run`, which applies a mutation, and `restore`, which recovers from a run that
//! was killed. The exit codes are the table of the crate's documentation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::command::{self, End, Finished};
use crate::harness::{
    git_answer, lines_of, plan_replace, record_dir, restore_verdict, single_hunk_diff,
    target_is_mutable, PlanError, Record, RestoreVerdict, REPOSITORY_VARIABLES,
};
use crate::interrupt::Interrupt;
use crate::output::runs_rust_tests;
use crate::print::{complain, say};
use crate::RunArgs;

/// The recovery record of the repository that holds `root`, or `None`, said, when git cannot name
/// its directory: the run has not started, so the caller exits 2.
fn locate_record(root: &Path) -> Option<Record> {
    match record_dir(root) {
        Some(dir) => Some(Record::at(dir)),
        None => {
            complain!(
                "cannot locate the git directory of {}; the mutation record lives there, so the \
                 project must be inside a git working tree",
                root.display()
            );
            None
        }
    }
}

/// A mutation ready to be written, with everything needed to undo it already on disk.
struct Planned {
    pre_image: String,
    mutant: String,
}

pub(crate) fn run_hand_mutation(root: &Path, args: &RunArgs) -> ExitCode {
    let args = &RunArgs {
        file: as_git_spells_it(&args.file),
        ..args.clone()
    };
    let file = args.file.as_str();
    // An empty probe names no command; refused before anything is claimed, as a bad argument.
    let probe = args.build.as_deref().map(probe_words);
    if probe.as_ref().is_some_and(Vec::is_empty) {
        complain!("--build was given an empty command");
        return ExitCode::from(2);
    }
    let target = match target_is_mutable(root, file) {
        Ok(target) => target,
        Err(e) => {
            complain!("{e}{}", where_else(root, file).unwrap_or_default());
            return ExitCode::from(2);
        }
    };
    if let Some(note) = where_else(root, file) {
        say!("note: --file starts at {}{note}", root.display());
    }

    let Some(record) = locate_record(root) else {
        return ExitCode::from(2);
    };
    let interrupt = Interrupt::watch();
    // Claiming the directory is atomic, so of two runs racing here exactly one proceeds. Checking
    // for a record and then writing one is not the same thing: both runs pass the check, both
    // write, and the files left behind mix the two runs.
    if let Err(e) = record.claim() {
        complain!(
            "cannot claim the mutation record at {}: {e}\n\
             A run already holds it, or a previous one was killed. \
             `mutate restore` puts that run's file back; \
             `mutate restore --discard` drops the record without writing anything.",
            record.dir.display()
        );
        return ExitCode::from(2);
    }

    let planned = prepare(root, args, probe.as_deref(), &target, &record, &interrupt);
    let Planned { pre_image, mutant } = match planned {
        Ok(planned) => planned,
        Err(reason) => {
            complain!("{reason}");
            let _ = record.clear();
            interrupt.end_if_received();
            return ExitCode::from(2);
        }
    };

    if let Err(e) = record.write_target(&target, &mutant) {
        complain!("cannot write the mutant: {e}");
        // A write that fails before opening the file, as on a read-only target, leaves it as it
        // was, and the record then protects nothing and would block every later run. A write that
        // fails after the open has truncated the file, and the record holds the only copy of its
        // content, so it stays.
        if fs::read_to_string(&target).ok().as_deref() == Some(pre_image.as_str()) {
            let _ = record.clear();
            return ExitCode::from(2);
        }
        complain!(
            "{file} no longer holds its content; its pre-image is at {}/pre-image, and \
             `mutate restore` writes it back",
            record.dir.display()
        );
        return ExitCode::FAILURE;
    }
    // The mutant is in the file from here to `unwind`. Nothing in between may print by itself, since
    // a stalled reader would then hold it there, per `design@mutate@hard-kill-leaves-the-command`.
    let applied = format!(
        "mutation applied to {file}, first changed line {}\n",
        first_changed_line(&pre_image, &mutant)
    );
    let verdict = observe(root, args, probe.as_deref(), applied, &interrupt);
    let left = unwind(root, &record, &target, file);
    let verdict = match left {
        Left::Mutant => verdict,
        // Nobody knows which text the command read.
        Left::Other => Verdict::None(format!(
            "{file} did not hold the mutant any more when the command ended"
        )),
        Left::Unrestored => Verdict::None(format!(
            "{file} could not be put back, for the reason above. It needs a look"
        )),
    };
    say!("{file}: {verdict}");
    interrupt.end_if_received();
    match (verdict, left) {
        (Verdict::None(_), _) | (_, Left::Unrestored) => ExitCode::FAILURE,
        _ => ExitCode::SUCCESS,
    }
}

/// Everything before the target is written: the mutant, the baseline and the record on disk. An
/// error is the reason the run stops, and the caller drops the claim.
fn prepare(
    root: &Path,
    args: &RunArgs,
    probe: Option<&[String]>,
    target: &Path,
    record: &Record,
    interrupt: &Interrupt,
) -> Result<Planned, String> {
    let file = args.file.as_str();
    // A nested project shares the record of its repository, and the same relative path names
    // another file from another root.
    root.canonicalize()
        .and_then(|path| fs::write(record.dir.join("root"), path.as_os_str().as_encoded_bytes()))
        .map_err(|e| format!("cannot identify the mutation root: {e}"))?;
    let pre_image = fs::read_to_string(target).map_err(|e| format!("cannot read {file}: {e}"))?;
    let (mutant, patch) = plan(root, args, record, &pre_image)?;

    if !args.no_baseline {
        baseline(root, args, probe, interrupt)?;
        // The baseline can run for minutes, and an editor or a formatter may save the file
        // meanwhile. The mutant was planned from the content read before it, so writing it now
        // would replace that save.
        if fs::read_to_string(target).ok().as_deref() != Some(pre_image.as_str()) {
            return Err(format!(
                "{file} changed while the baseline ran; nothing was written. Run again over the \
                 file as it is now."
            ));
        }
    }
    record
        .write(file, &pre_image, &mutant, patch.as_deref())
        .map_err(|e| format!("cannot write the recovery record: {e}"))?;
    if interrupt.received() {
        return Err(INTERRUPTED.to_string());
    }
    Ok(Planned { pre_image, mutant })
}

const INTERRUPTED: &str = "interrupted before the mutation was applied; no file was changed";

/// The mutant, and the patch that a reverse by hand would use.
fn plan(
    root: &Path,
    args: &RunArgs,
    record: &Record,
    pre_image: &str,
) -> Result<(String, Option<String>), String> {
    let file = args.file.as_str();
    // The declaration of the arguments admits exactly one of the two forms.
    let Some(path) = &args.patch else {
        let old = args.replace.as_deref().unwrap_or_default();
        let new = args.with.as_deref().unwrap_or_default();
        let mutant = plan_replace(pre_image, old, new).map_err(|e| match e {
            PlanError::NotUnique(_) => format!(
                "{file}: {e}. It starts on lines {}. Take in more of the text around the one you \
                 mean, or write a --patch.",
                lines_of(pre_image, old)
            ),
            e => format!("{file}: {e}"),
        })?;
        let patch = single_hunk_diff(pre_image, &mutant, file);
        return Ok((mutant, patch));
    };
    let path = root.join(path);
    let patch = fs::read_to_string(&path)
        .map_err(|e| format!("cannot read the patch {}: {e}", path.display()))?;
    if let Some(other) = patch_paths(&patch, file).into_iter().find(|p| p != file) {
        return Err(format!(
            "the patch names {other}, which is not {file}; a mutation changes the one file --file \
             names"
        ));
    }
    // Applied to a scratch copy, so that a patch whose context moved never reaches the tree and
    // the record is complete before the file is touched.
    let mutant = apply_to_scratch(record, pre_image, file, &patch)
        .map_err(|e| format!("the patch does not apply to {file}:\n{e}"))?;
    if mutant == pre_image {
        return Err(format!(
            "the patch does not change {file}; the run would measure the unmutated tree"
        ));
    }
    Ok((mutant, Some(patch_for_reverse(&patch, file))))
}

/// `file` without `.` in it and with `/` between its parts, as a patch names it.
fn as_git_spells_it(file: &str) -> String {
    let path = Path::new(file);
    if path.is_absolute() {
        return file.to_string();
    }
    let parts: Vec<_> = path
        .components()
        .filter(|part| *part != std::path::Component::CurDir)
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}

/// `patch` with only its `---` and `+++` lines and its hunks, for a reversal by hand. Those lines
/// name `a/<file>` and `b/<file>`, also where the caller's name a file at the root without `a/`,
/// since the printed `-p1` takes one directory away.
///
/// Under a `diff --git` line, Git takes the paths from the top of the repository. In a project
/// below it, `git apply -R` then skips the file as one outside the directory, says nothing and
/// succeeds, with the mutation still there.
fn patch_for_reverse(patch: &str, file: &str) -> String {
    patch
        .split_inclusive('\n')
        .filter(|line| {
            line.starts_with([' ', '+', '-', '@', '\\'])
                || line.trim_end_matches(['\r', '\n']).is_empty()
        })
        .map(|line| match line.get(..4) {
            Some("--- ") => format!("--- a/{file}\n"),
            Some("+++ ") => format!("+++ b/{file}\n"),
            _ => line.to_string(),
        })
        .collect()
}

/// Runs the probe and the command over the original. Over a command that already fails, every
/// mutation would read as caught.
fn baseline(
    root: &Path,
    args: &RunArgs,
    probe: Option<&[String]>,
    interrupt: &Interrupt,
) -> Result<(), String> {
    // The probe goes first. A command that builds nothing, such as a script calling a built binary,
    // would otherwise run on whatever the target directory holds, a previous mutant included.
    if let Some(probe) = probe {
        let heading = format!("baseline: build probe: {}\n", probe.join(" "));
        let finished = command::run(root, &heading, probe, interrupt)?;
        succeeded(&finished).map_err(|how| {
            format!(
                "the build probe already fails over the unmutated tree, so no mutant could be told \
                 from it: {how}"
            )
        })?;
    }
    let heading = "baseline: running the command over the unmutated tree\n";
    let finished = command::run(root, heading, &args.command, interrupt)?;
    if ran_no_test(&args.command, &finished) {
        return Err(
            "the command runs no test, so no mutation could be caught. Check the name of the test \
             and the package."
                .to_string(),
        );
    }
    succeeded(&finished).map_err(|how| {
        format!(
            "the command already fails over the unmutated tree, so every mutation would read as \
             caught: {how}\nFix that first, or pass --no-baseline when the failure is expected and \
             understood."
        )
    })?;
    Ok(())
}

/// Whether `cargo test` or nextest ran and selected no test at all.
fn ran_no_test(command: &[String], finished: &Finished) -> bool {
    let succeeded = match finished.end {
        End::Success => true,
        End::Failure(_) => false,
        End::Signal(_) | End::Interrupted => return false,
    };
    runs_rust_tests(command) && finished.output.shows_no_test_ran(succeeded)
}

fn succeeded(finished: &Finished) -> Result<(), String> {
    match &finished.end {
        End::Success => Ok(()),
        End::Failure(status) => Err(finished.output.of_failure(status)),
        End::Signal(status) => Err(format!("it was ended by {status}")),
        End::Interrupted => Err(INTERRUPTED.to_string()),
    }
}

/// What a run found out, and the evidence shown beside it.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Caught(String),
    Survived(String),
    Unmutatable(String),
    /// The run cannot say, for the reason given.
    None(String),
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verdict::Caught(evidence) => write!(f, "caught, {evidence}"),
            Verdict::Survived(evidence) => write!(f, "SURVIVED, {evidence}"),
            Verdict::Unmutatable(evidence) => write!(
                f,
                "unmutatable here, the build probe failed over the mutant: {evidence}"
            ),
            Verdict::None(reason) => write!(f, "no verdict, {reason}"),
        }
    }
}

/// Runs the probe and the command over the mutant. `heading` is shown before the first of them.
fn observe(
    root: &Path,
    args: &RunArgs,
    probe: Option<&[String]>,
    mut heading: String,
    interrupt: &Interrupt,
) -> Verdict {
    if let Some(probe) = probe {
        heading += &format!("build probe: {}\n", probe.join(" "));
        match command::run(root, &heading, probe, interrupt) {
            Ok(finished) => match finished.end {
                End::Success => {}
                End::Failure(status) => {
                    return Verdict::Unmutatable(finished.output.of_failure(&status))
                }
                End::Signal(status) => {
                    return Verdict::None(format!("the build probe was ended by {status}"))
                }
                End::Interrupted => return Verdict::None("the run was interrupted".to_string()),
            },
            Err(e) => return Verdict::None(e),
        }
        heading.clear();
    }
    heading += &format!("running: {}\n", args.command.join(" "));
    match command::run(root, &heading, &args.command, interrupt) {
        Ok(finished) => judge(&args.command, probe.is_some(), &finished),
        Err(e) => Verdict::None(e),
    }
}

/// Reads the result of the command over the mutant.
fn judge(command: &[String], probed: bool, finished: &Finished) -> Verdict {
    if ran_no_test(command, finished) {
        return Verdict::None("the command ran no test".to_string());
    }
    let output = &finished.output;
    match &finished.end {
        End::Success => Verdict::Survived(output.of_success()),
        End::Failure(status) => {
            let evidence = output.of_failure(status);
            Verdict::Caught(if probed || output.saw_a_failed_test() {
                evidence
            } else {
                format!("{evidence}. No --build probe ran, so the mutant may not even compile")
            })
        }
        End::Signal(status) => Verdict::None(format!("the command was ended by {status}")),
        End::Interrupted => Verdict::None("the run was interrupted".to_string()),
    }
}

/// The probe's words: `--build` runs with no shell, split on whitespace.
fn probe_words(build: &str) -> Vec<String> {
    build.split_whitespace().map(String::from).collect()
}

/// The number of the first line that differs, line endings included. Lines added after the last
/// one start at the line after it.
fn first_changed_line(before: &str, after: &str) -> usize {
    let same = before
        .split_inclusive('\n')
        .zip(after.split_inclusive('\n'))
        .take_while(|(a, b)| a == b)
        .count();
    same + 1
}

/// Says that another file could be meant by `file`, seen from the working directory or from the top
/// of the repository. The path is always taken from `root`.
fn where_else(root: &Path, file: &str) -> Option<String> {
    let root = root.canonicalize().ok()?;
    let target = root.join(file).canonicalize().ok();
    let here = std::env::current_dir().ok();
    let top = git_answer(&root, &["rev-parse", "--show-toplevel"]).map(PathBuf::from);
    [here, top]
        .into_iter()
        .flatten()
        .filter_map(|dir| dir.join(file).canonicalize().ok())
        .find(|other| other.is_file() && Some(other) != target.as_ref())
        .map(|other| match other.strip_prefix(&root) {
            Ok(inside) => format!(
                ". For the file in the working directory, pass --file {}",
                inside.display()
            ),
            Err(_) => format!(". {} is another file", other.display()),
        })
}

/// What the target held when the command had ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Left {
    /// The mutant. The original is back.
    Mutant,
    /// The original already, or nothing. The original is there now.
    Other,
    /// Something this tool does not overwrite. The record stands.
    Unrestored,
}

/// Puts the target back, or refuses and says what to run.
fn unwind(root: &Path, record: &Record, target: &Path, file: &str) -> Left {
    let recorded = match record.read() {
        Ok(r) => r,
        Err(e) => {
            complain!("cannot read the recovery record: {e}");
            return Left::Unrestored;
        }
    };
    let current = match fs::read(target) {
        Ok(bytes) => bytes,
        // The command deleted the target. Writing the pre-image back cannot remove anything,
        // because there is nothing there to remove, and refusing would strand the record and
        // block every later run.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // A dangling symlink reads as not found, and `fs::write` would follow it out of the
            // project.
            if fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink()) {
                complain!(
                    "{file} is now a dangling symlink; refusing to write through it. The pre-image \
                     is at {}/pre-image.",
                    record.dir.display()
                );
                return Left::Unrestored;
            }
            match record.write_target(target, &recorded.pre_image) {
                Ok(()) => {
                    let _ = record.clear();
                    say!("{file} was gone; its pre-image has been written back");
                    return Left::Other;
                }
                Err(e) => {
                    complain!(
                        "{file} is gone and its pre-image could not be written back: {e}\n\
                         The pre-image is at {}/pre-image.",
                        record.dir.display()
                    );
                    return Left::Unrestored;
                }
            }
        }
        Err(e) => {
            complain!(
                "cannot read {file} to restore it: {e}\nThe pre-image is at {}/pre-image.",
                record.dir.display()
            );
            return Left::Unrestored;
        }
    };
    let unfinished = record.left_unfinished(&current, &recorded);
    let verdict = match std::str::from_utf8(&current) {
        Ok(text) => restore_verdict(text, &recorded.mutant, &recorded.pre_image),
        Err(_) => RestoreVerdict::FileChanged,
    };
    let verdict = match verdict {
        RestoreVerdict::FileChanged if unfinished => RestoreVerdict::Safe,
        verdict => verdict,
    };
    match verdict {
        RestoreVerdict::Safe => {
            // The command may have replaced the path with a symlink since the run began, and
            // `fs::write` follows one — over whatever sits at the far end, which has included
            // this record's own files.
            if fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink()) {
                complain!(
                    "{file} is now a symlink; refusing to write through it. The pre-image is at \
                     {}/pre-image.",
                    record.dir.display()
                );
                return Left::Unrestored;
            }
            if let Err(e) = record.write_target(target, &recorded.pre_image) {
                complain!(
                    "cannot restore {file}: {e}\n\
                     It may hold only a part of its content. The original is at {}/pre-image. Once \
                     the cause is gone, such as a full disk, `mutate restore` writes it back.",
                    record.dir.display()
                );
                return Left::Unrestored;
            }
            let _ = record.clear();
            say!("{file} restored");
            Left::Mutant
        }
        RestoreVerdict::AlreadyRestored => {
            let _ = record.clear();
            say!("{file} already held its pre-image; nothing to restore");
            Left::Other
        }
        RestoreVerdict::FileChanged => {
            // Writing the pre-image here would take the concurrent edit with it. The record stays
            // on disk so nothing is lost and the repair is the caller's to choose.
            //
            // There is deliberately no automatic discharge. `git apply --check` succeeding was
            // tried as a proof that the mutant had gone, and it is not one: a patch applies
            // wherever its text can be placed, at any offset, so a command that duplicated the
            // region satisfied the check while the mutant sat at the site — and the record, the
            // only copy of the pre-image, was then deleted. Discharging is the caller's word,
            // through `--discard`, which writes nothing.
            let patch = record.dir.join("mutation.patch");
            complain!(
                "{file} changed while the mutation was applied, so it is NOT the mutant this run \
                 wrote.\nNothing has been written. The pre-image is at {}/pre-image.",
                record.dir.display()
            );
            if patch.is_file() {
                let shown = patch.strip_prefix(root).unwrap_or(&patch).display();
                // A reverse matches the hunk's three context lines, so an edit within them makes
                // it refuse. `-C1` narrows that to one line either side and recovers an edit two
                // or more lines away; an edit adjacent to the mutation, or on it, reverses under
                // neither, as `design@mutate@restore-by-comparison` records the measurement.
                // Without `-p1`, Git guesses how many directories to take off the name, and guesses
                // wrong for `pkg/m.py` in a project that is itself in a directory `pkg`, per
                // `grounding@version-control@applying-a-patch`. Git for Windows would turn every
                // line ending of the file into its own without the setting.
                complain!(
                    "To reverse just the mutation, keeping your edit, in {}:\n  \
                     git -c core.autocrlf=false apply -R -p1 {shown}\n\
                     If that refuses because your edit is inside the patch's context:\n  \
                     git -c core.autocrlf=false apply -R -p1 -C1 {shown}\n\
                     Then, once you have checked the mutation is gone:\n  \
                     mutate restore --discard",
                    root.display()
                );
            }
            Left::Unrestored
        }
    }
}

pub(crate) fn restore_record(root: &Path, discard: bool) -> ExitCode {
    let Some(record) = locate_record(root) else {
        return ExitCode::from(2);
    };
    if !record.claimed() {
        say!("no mutation record; nothing to restore");
        return ExitCode::SUCCESS;
    }
    // A restore during a live run puts the pre-image back underneath it, so that run's command is
    // measured over unmutated code and reports SURVIVED with its `mutation applied` line already
    // printed — both trust anchors present, both wrong. This guards `--discard` as well, since
    // dropping a live run's record deletes the only copy of its pre-image.
    if record.owner_is_alive() {
        complain!(
            "the run that claimed the record at {} is still going. Restoring now would un-mutate \
             its file underneath it, and its verdict would be taken over unmutated code. Wait for \
             it to finish, or stop it first.",
            record.dir.display()
        );
        return ExitCode::from(2);
    }
    // The escape for a mutation the caller unwound by some route this tool cannot recognise.
    // It writes nothing to the target, so it cannot lose content whatever the tree holds; all
    // it discards is the harness's claim that something may still be applied.
    if discard {
        let dir = record.dir.clone();
        match record.clear() {
            Ok(()) => {
                say!("record at {} discarded; no file was written", dir.display());
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                complain!("cannot remove the record: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    // Claimed but never completed: a run was interrupted between taking the directory and writing
    // the record, which is before it touches the target. Nothing is mutated, and only the claim
    // is in the way.
    if !record.exists() {
        complain!(
            "the record at {} is incomplete, so the run that claimed it never reached the target. \
             Nothing needs restoring; `mutate restore --discard` drops the claim.",
            record.dir.display()
        );
        return ExitCode::FAILURE;
    }
    match fs::read(record.dir.join("root")) {
        Ok(saved)
            if root
                .canonicalize()
                .is_ok_and(|p| p.as_os_str().as_encoded_bytes() == saved) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (), // earlier record format
        saved => {
            complain!(
                "the record is of a run whose paths start at {}, and here they start at {}. Run \
                 `mutate restore` from there.",
                saved.map_or("another directory".into(), |s| {
                    String::from_utf8_lossy(&s).into_owned()
                }),
                root.display()
            );
            return ExitCode::from(2);
        }
    }
    let recorded = match record.read() {
        Ok(r) => r,
        Err(e) => {
            complain!("cannot read the recovery record: {e}");
            // 1, not 2. The record still stands and the target may still hold the mutant, and
            // both of those are what 1 means here. This is the one restore failure that has
            // already passed the preconditions.
            return ExitCode::FAILURE;
        }
    };
    let target = root.join(&recorded.target);
    match unwind(root, &record, &target, &recorded.target) {
        Left::Mutant | Left::Other => ExitCode::SUCCESS,
        Left::Unrestored => ExitCode::FAILURE,
    }
}

/// Applies `patch` to `pre_image` in a scratch repository and returns the result, so the mutant
/// is known before the real file is touched.
///
/// The scratch is [`Record::scratch`], inside the claim: no other run meets it, and a run killed
/// here leaves it in the claim that `restore --discard` drops whole. A removal that fails leaves it
/// there too, until the record is cleared.
fn apply_to_scratch(
    record: &Record,
    pre_image: &str,
    rel_path: &str,
    patch: &str,
) -> Result<String, String> {
    let dir = record.scratch();
    let result = apply_in(&dir, pre_image, rel_path, patch);
    let _ = fs::remove_dir_all(&dir);
    result
}

/// The paths a patch names in its `---`, `+++` and `diff --git` lines, without their `a/` and `b/`
/// prefixes, `/dev/null` left out. A `diff --git` line separates its two names by a space, which
/// `file` can hold too, so a line that names it twice is recognised whole.
fn patch_paths(patch: &str, file: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let both = format!("diff --git a/{file} b/{file}");
    for line in patch.lines().filter(|line| *line != both) {
        let names: Vec<&str> = if let Some(rest) = line.strip_prefix("diff --git ") {
            rest.split_whitespace().collect()
        } else if let Some(rest) = line.strip_prefix("--- ").or(line.strip_prefix("+++ ")) {
            rest.split('\t').next().into_iter().collect()
        } else {
            continue;
        };
        for name in names {
            let name = name.trim();
            if name == "/dev/null" {
                continue;
            }
            let name = name
                .strip_prefix("a/")
                .or(name.strip_prefix("b/"))
                .unwrap_or(name);
            paths.push(name.to_string());
        }
    }
    paths
}

/// The body of [`apply_to_scratch`], whose caller removes `dir` on every path.
fn apply_in(dir: &Path, pre_image: &str, rel_path: &str, patch: &str) -> Result<String, String> {
    fs::create_dir(dir).map_err(|e| e.to_string())?;

    // The repository is a directory of the scratch, and the patch sits beside it, so no target
    // path, a root file or a directory named `m.patch` included, meets the patch's own path.
    let tree = dir.join("tree");
    let staged = tree.join(rel_path);
    if let Some(parent) = staged.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&staged, pre_image).map_err(|e| e.to_string())?;
    fs::write(dir.join("m.patch"), patch).map_err(|e| e.to_string())?;

    git_in(&tree, &["init", "-q", "."])?;
    // `info/attributes` goes before the machine's attributes and before the target's own, where it is a
    // `.gitattributes`. The directory is the template's, which a machine can leave without it.
    let info = tree.join(".git/info");
    fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    fs::write(info.join("attributes"), ATTRIBUTES).map_err(|e| e.to_string())?;
    git_in(&tree, &["apply", "../m.patch"])?;
    fs::read_to_string(&staged).map_err(|e| e.to_string())
}

/// The attributes of the scratch's repository: every file is the bytes it holds, with no conversion. A file that is
/// no text takes none under `core.autocrlf` either.
const ATTRIBUTES: &str = "* -text -ident -filter -working-tree-encoding\n";

/// Runs git in `dir`, the scratch's repository, about that repository. Git started from a hook, an
/// alias or a rebase exports the variables of its own repository: under them `init` writes to that
/// repository's configuration, and in a linked worktree marks it bare, and `apply` takes its paths
/// from that repository's work tree. `GIT_INDEX_FILE` needs no removal, since neither call reads an
/// index.
///
/// It converts nothing that the machine's git is set to convert, per
/// `design@mutate@git-converts-no-line-ending`: under [`ATTRIBUTES`], no line ending, neither by an
/// attribute nor by `core.autocrlf`, which Git for Windows sets to `true` by default, no keyword, no
/// filter and no encoding; no whitespace, which `apply.whitespace=fix` strips from an added line; and no
/// context line that differs by its spaces, which `apply.ignoreWhitespace=change` takes. `apply` would
/// otherwise write a mutant other
/// than the one the patch names, and a patch that changes nothing would give one, whose verdict is
/// `SURVIVED`.
fn git_in(dir: &Path, args: &[&str]) -> Result<(), String> {
    let mut command = Command::new("git");
    command
        .args(["-c", "apply.whitespace=nowarn"])
        .args(["-c", "apply.ignoreWhitespace=no"])
        .args(args)
        .current_dir(dir);
    for variable in REPOSITORY_VARIABLES {
        command.env_remove(variable);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_success_or_a_failure_without_a_test_is_told_apart_by_the_command() {
        let words = |line: &str| line.split(' ').map(String::from).collect::<Vec<_>>();
        let finished = |end: End, text: &str| {
            let mut output = crate::output::Output::default();
            output.take(crate::output::Stream::Out, text.as_bytes());
            output.finish(false);
            Finished { end, output }
        };
        let none = "test result: ok. 0 passed; 0 failed; 3 filtered out\n";
        let cargo = words("cargo test wrong_name");

        let verdict = judge(&cargo, true, &finished(End::Success, none));
        assert!(matches!(verdict, Verdict::None(_)), "{verdict}");
        // Another tool may have checked more than what it printed about Rust tests.
        let verdict = judge(&words("just check"), true, &finished(End::Success, none));
        assert!(verdict.to_string().starts_with("SURVIVED, "), "{verdict}");
        assert!(
            verdict.to_string().contains("no test that ran"),
            "{verdict}"
        );
        // The binary that held the test died before its summary.
        let failure = || End::Failure("exit status: 101".to_string());
        let verdict = judge(&cargo, true, &finished(failure(), none));
        assert!(matches!(verdict, Verdict::Caught(_)), "{verdict}");

        // Once a test failed, the mutant certainly compiled.
        let failed = "test result: FAILED. 0 passed; 1 failed\n";
        let caught = |text, probed| judge(&cargo, probed, &finished(failure(), text)).to_string();
        assert!(!caught(failed, false).contains("--build"));
        assert!(caught("", false).contains("No --build probe ran"));
        assert!(!caught("", true).contains("--build"));
    }

    #[test]
    fn the_first_changed_line_is_found_at_the_end_of_the_file_too() {
        for (before, after, line) in [
            ("a\nb\n", "a\nB\n", 2),
            ("a\nb\n", "a\nb\nc\n", 3),
            ("a\nb\n", "a\n", 2),
            ("a\nb\n", "a\r\nb\n", 1),
            ("a", "a\n", 1),
        ] {
            assert_eq!(
                first_changed_line(before, after),
                line,
                "{before:?} {after:?}"
            );
        }
    }

    // A target can have the name of the patch file in the scratch.
    #[test]
    fn a_target_named_as_the_patch_applies() {
        let base =
            tempfile::TempDir::with_prefix("klarch-mutate-scratch-").expect("creating the sandbox");
        let record = Record::at(base.path().join("record"));
        record.claim().expect("claiming");
        for rel in ["m.patch", "m.patch/x.txt"] {
            let patch = format!("--- a/{rel}\n+++ b/{rel}\n@@ -1 +1 @@\n-SITE\n+MUT\n");
            let applied = apply_to_scratch(&record, "SITE\n", rel, &patch);
            assert_eq!(applied, Ok("MUT\n".to_string()), "{rel}");
        }
    }

    // A failed plan clears the whole record after it, so only the function itself can show this.
    #[test]
    fn the_scratch_is_removed_whether_the_patch_applies_or_not() {
        let base =
            tempfile::TempDir::with_prefix("klarch-mutate-scratch-").expect("creating the sandbox");
        let record = Record::at(base.path().join("record"));
        record.claim().expect("claiming");
        let patch = "--- a/f\n+++ b/f\n@@ -1 +1 @@\n-SITE\n+MUT\n";
        let applied = apply_to_scratch(&record, "SITE\n", "f", patch);
        assert_eq!(applied, Ok("MUT\n".to_string()));
        assert!(!record.scratch().exists(), "after a patch that applies");
        assert!(apply_to_scratch(&record, "other\n", "f", patch).is_err());
        assert!(!record.scratch().exists(), "after a patch that does not");
    }
}
