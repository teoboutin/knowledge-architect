//! The two modes: `run`, which applies a mutation, and `restore`, which recovers from a run that
//! was killed. The exit codes are the table of the crate's documentation.

use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use knowledge_architect_git::{git, top_level};

use crate::command::{self, End, Finished};
use crate::harness::{
    lines_of, plan_replace_at, record_dir, restore_verdict, single_hunk_diff, target_is_mutable,
    PlanError, Record, RestoreVerdict,
};
use crate::interrupt::Interrupt;
use crate::others::Before;
use crate::output::{first_of, runs_rust_tests};
use crate::print::{complain, say};
use crate::RunArgs;

/// The recovery record of the repository that holds `root`. Where git cannot name its directory, this
/// prints so and the caller exits with 2.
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
    others: io::Result<Before>,
}

pub(crate) fn run_hand_mutation(root: &Path, args: &RunArgs) -> ExitCode {
    let args = &RunArgs {
        file: as_git_spells_it(&args.file),
        ..args.clone()
    };
    let file = args.file.as_str();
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
    // Where the claim fails, the record can be another run's, so leave it alone. After a claim that
    // succeeds, every return has to clear the record, or leave it because the file needs it. A record
    // left behind refuses every later run.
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
    let Planned {
        pre_image,
        mutant,
        others,
    } = match planned {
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
        // A write that fails before it opens the file, as on a read-only one, changed nothing, and the
        // record would only block later runs. One that fails later has emptied the file, and the
        // record then holds the only copy of its content.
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
    // a stalled reader would then hold it there, per `design@mutate@what-can-leave-a-mutant-or-a-command-behind`.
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
    // On the line of the verdict, since many callers keep that line alone.
    say!("{file}: {verdict}{}", others_changed(root, file, &others));
    interrupt.end_if_received();
    match (verdict, left) {
        (Verdict::None(_), _) | (_, Left::Unrestored) => ExitCode::FAILURE,
        (
            Verdict::Caught(_) | Verdict::Survived(_) | Verdict::Unmutatable(_),
            Left::Mutant | Left::Other,
        ) => ExitCode::SUCCESS,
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
    // Before the baseline, which can write other files too.
    let others = Before::look(root);

    if !args.no_baseline {
        baseline(root, args, probe, interrupt)?;
        // The baseline can take minutes, and an editor or a formatter may save the file meanwhile. The
        // mutant comes from the earlier content and would replace that save.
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
    Ok(Planned {
        pre_image,
        mutant,
        others,
    })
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
    // clap admits exactly one of the two forms. A third one would arrive here as an empty `--replace`.
    let Some(path) = &args.patch else {
        let old = args.replace.as_deref().unwrap_or_default();
        let new = args.with.as_deref().unwrap_or_default();
        let mutant = plan_replace_at(pre_image, old, new, args.line).map_err(|e| {
            let lines = lines_of(pre_image, old);
            match (e, args.line) {
                (e @ PlanError::NotUnique(_), None) => format!(
                    "{file}: {e}. It starts on lines {lines}. Name one of them with --line, take in \
                     more of the text around the one you mean, or write a --patch."
                ),
                (PlanError::NotUnique(n), Some(line)) => format!(
                    "{file}: the pattern starts {n} times on line {line}. Take in more of the text \
                     around the one you mean, or write a --patch."
                ),
                (PlanError::NotFound, Some(line)) if !lines.is_empty() => format!(
                    "{file}: the pattern does not start on line {line}. Lines where it starts: {lines}."
                ),
                (e, _) => format!("{file}: {e}"),
            }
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
    // Applied to a copy, so that a patch that does not fit never reaches the file, and the record is
    // complete before the file is touched.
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
/// name `a/<file>` and `b/<file>` even where the caller's have no `a/`, since the printed `-p1` takes
/// one directory away.
///
/// Under a `diff --git` line, Git takes the paths from the top of the repository. In a project below
/// it, `git apply -R` then leaves the mutation there, says nothing and succeeds. Git 2.53.0.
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

/// What a verdict adds about other files than `file`. It does not say who wrote them, since another
/// session can work in the same checkout.
fn others_changed(root: &Path, file: &str, before: &io::Result<Before>) -> String {
    let changed = match before.as_ref().map(Before::changed_since) {
        Ok(Ok(changed)) => changed,
        _ => return ". Git could not tell whether other files changed".to_string(),
    };
    // `changed` holds paths without symlinks.
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let names: Vec<String> = changed
        .iter()
        .map(|path| path.strip_prefix(&root).unwrap_or(path))
        .map(|path| as_git_spells_it(&path.to_string_lossy()))
        .filter(|name| name != file)
        .collect();
    if names.is_empty() {
        return String::new();
    }
    format!(
        ". Also changed during the run, and not put back: {}",
        first_of(&names)
    )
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
    let top = top_level(&root).ok().flatten();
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
        // The command deleted the target. Nothing is there to lose, and refusing would leave the record
        // to block every later run.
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
            // The command may have put a symlink here that leads to the same text, as to the record's
            // own `mutant`, and `fs::write` would follow it.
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
            // Writing the pre-image would lose somebody's edit, so the record stays and the caller
            // chooses. Never drop the record because `git apply --check` accepts the patch. Git finds
            // a place for it wherever its text fits, so a copy of the region is enough while the
            // mutant is still there. See `design@mutate@restore-by-comparison`.
            let patch = record.dir.join("mutation.patch");
            complain!(
                "{file} changed while the mutation was applied, so it is NOT the mutant this run \
                 wrote.\nNothing has been written. The pre-image is at {}/pre-image.",
                record.dir.display()
            );
            if patch.is_file() {
                let shown = patch.strip_prefix(root).unwrap_or(&patch).display();
                // `-C1` asks for one line of context instead of three, and so allows an edit two or
                // three lines away. Without `-p1`, Git guesses how many directories to take off the
                // name, and guesses wrong for `pkg/m.py` in a project that is itself in a directory
                // `pkg`. See `grounding@version-control@applying-a-patch`. Without the setting, Git
                // for Windows turns every line ending of the file into its own.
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
    // Restoring under a live run would have its command measure the original, and it would report
    // SURVIVED. `--discard` is refused too, since the record holds the only copy of the original.
    if record.owner_is_alive() {
        complain!(
            "the run that claimed the record at {} is still going. Restoring now would un-mutate \
             its file underneath it, and its verdict would be taken over unmutated code. Wait for \
             it to finish, or stop it first.",
            record.dir.display()
        );
        return ExitCode::from(2);
    }
    // Only the caller can say that the mutation is gone. This writes nothing to the target.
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
    // The run was stopped before its record was complete, so before it touched the target. Only the
    // claim is in the way.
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
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (), // written by 0.12 or older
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
            // 1 and not 2, since the target may still hold the mutant.
            return ExitCode::FAILURE;
        }
    };
    let target = root.join(&recorded.target);
    match unwind(root, &record, &target, &recorded.target) {
        Left::Mutant | Left::Other => ExitCode::SUCCESS,
        Left::Unrestored => ExitCode::FAILURE,
    }
}

/// Applies `patch` to `pre_image` in a scratch repository and returns the result.
///
/// The scratch is [`Record::scratch`], inside the claim. No other run meets it there, and
/// `restore --discard` removes it with the claim if this run is killed here.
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
/// `file` can hold too, so a line that names it twice is recognised whole. A removed line that starts
/// with two dashes and a space is taken for a header, see
/// `issue@mutate@mutate-misses-late-failures-and-refuses-double-dash-patches`.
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

    // The patch sits beside the repository and not in it, since a target can have any name, `m.patch`
    // included.
    let tree = dir.join("tree");
    let staged = tree.join(rel_path);
    if let Some(parent) = staged.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&staged, pre_image).map_err(|e| e.to_string())?;
    fs::write(dir.join("m.patch"), patch).map_err(|e| e.to_string())?;

    git_in(&tree, &["init", "-q", "."])?;
    // `info/attributes` wins over the machine's attributes and over the target itself where that is a
    // `.gitattributes`. A machine's template can leave the directory out.
    let info = tree.join(".git/info");
    fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    fs::write(info.join("attributes"), ATTRIBUTES).map_err(|e| e.to_string())?;
    git_in(&tree, &["apply", "../m.patch"])?;
    fs::read_to_string(&staged).map_err(|e| e.to_string())
}

/// The attributes of the scratch's repository. Every file is the bytes it holds: no line ending is
/// converted, not even under `core.autocrlf`, which Git for Windows turns on, and no keyword, filter
/// or encoding applies.
const ATTRIBUTES: &str = "* -text -ident -filter -working-tree-encoding\n";

/// Runs git in `dir`, the scratch's repository, so that a patch gives the same mutant on every
/// machine, per `design@mutate@patches-applied-without-git-conversions`. [`ATTRIBUTES`] does a part of it. Of the
/// two options here, the first keeps the spaces at the end of an added line, and the second refuses a
/// context line that differs in its spaces.
///
/// The library removes the variables by which a hook, an alias or a rebase names its own repository.
/// With them `init` would write to that repository's configuration, and from a linked worktree mark it
/// bare. `GIT_INDEX_FILE` stays, and neither call reads an index.
fn git_in(dir: &Path, args: &[&str]) -> Result<(), String> {
    git(dir)
        .args(["-c", "apply.whitespace=nowarn"])
        .args(["-c", "apply.ignoreWhitespace=no"])
        .args(args)
        .output()
        .map(|_| ())
        .map_err(|e| e.to_string())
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
