//! Plans a mutation that names one place in one file, keeps the record that survives a kill, and
//! tells whether the file may be restored. See `design@mutate@restore-by-comparison`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Unchanged lines on each side of a change, as many as `diff -u` writes.
const CONTEXT: usize = 3;

/// Why [`plan_replace`] planned no mutation. A run would have been about the unmutated file, or about
/// another mutation than the one described.
#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    /// The pattern occurs nowhere, so nothing would be mutated.
    NotFound,
    /// The pattern occurs at this many positions, so it does not say which one is meant.
    NotUnique(usize),
    /// The replacement equals the pattern, so the file would not change.
    NoChange,
    /// The pattern is empty and would match everywhere.
    EmptyPattern,
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::NotFound => write!(
                f,
                "the pattern does not occur in the target; the mutation would not have applied"
            ),
            PlanError::NotUnique(n) => write!(
                f,
                "the pattern occurs {n} times; a mutation must name exactly one site"
            ),
            PlanError::NoChange => {
                write!(
                    f,
                    "the replacement equals the pattern; the file would not change"
                )
            }
            PlanError::EmptyPattern => write!(f, "the pattern is empty"),
        }
    }
}

/// `source` with `new` in the place of `old`, which has to occur exactly once.
///
/// # Errors
///
/// Checked in this order: [`PlanError::EmptyPattern`] when `old` is empty,
/// [`PlanError::NoChange`] when `new` equals `old`, [`PlanError::NotFound`] when `old` occurs
/// nowhere in `source`, and [`PlanError::NotUnique`] when it occurs at more than one position,
/// overlapping occurrences counted.
pub fn plan_replace(source: &str, old: &str, new: &str) -> Result<String, PlanError> {
    if old.is_empty() {
        return Err(PlanError::EmptyPattern);
    }
    if old == new {
        return Err(PlanError::NoChange);
    }
    match placements(source, old).len() {
        0 => Err(PlanError::NotFound),
        1 => Ok(source.replacen(old, new, 1)),
        n => Err(PlanError::NotUnique(n)),
    }
}

/// The byte positions where `pat` starts, overlapping ones included. In `AAAA` there are two places
/// to change `AAA`, and `str::matches` reports one.
fn placements(source: &str, pat: &str) -> Vec<usize> {
    source
        .char_indices()
        .map(|(at, _)| at)
        .filter(|at| source[*at..].starts_with(pat))
        .collect()
}

/// For a message, the line of each place where `pat` starts. The first ten places.
pub(crate) fn lines_of(source: &str, pat: &str) -> String {
    let all = placements(source, pat);
    let mut lines: Vec<String> = all
        .iter()
        .take(10)
        .map(|at| (source[..*at].matches('\n').count() + 1).to_string())
        .collect();
    if all.len() > lines.len() {
        lines.push("...".to_string());
    }
    lines.join(", ")
}

/// The lines of `s` without their newlines, and whether the text ends with one. A patch has to mark
/// where it does not, or `git apply` refuses it.
fn split_lines(s: &str) -> (Vec<&str>, bool) {
    let ends_with_newline = s.ends_with('\n');
    let body = if ends_with_newline {
        &s[..s.len() - 1]
    } else {
        s
    };
    if body.is_empty() {
        return (
            if ends_with_newline {
                vec![""]
            } else {
                Vec::new()
            },
            ends_with_newline,
        );
    }
    (body.split('\n').collect(), ends_with_newline)
}

/// The change from `pre` to `post` as a unified diff, `None` when the two texts are equal.
///
/// There is always one hunk, from the first line that differs to the last. For changes in several
/// places it also replaces the lines between them.
///
/// `path` names the file in the `a/` and `b/` headers. Give it relative to the project's root, and
/// apply the patch there with `git apply -p1`. Without `-p1`, Git can guess the number of leading
/// directories wrongly.
///
/// The hunk carries three lines of context on each side. An edit of one of them makes `git apply -R`
/// refuse. With `-C1` it refuses only for an edit on the changed lines or next to them. See
/// `grounding@version-control@applying-a-patch`.
pub fn single_hunk_diff(pre: &str, post: &str, path: &str) -> Option<String> {
    if pre == post {
        return None;
    }
    let (pre_lines, pre_nl) = split_lines(pre);
    let (post_lines, post_nl) = split_lines(post);

    // What changed is what remains without the lines that both texts share at each end. The bound
    // keeps the two ends from overlapping where one text is a prefix of the other.
    let mut prefix = pre_lines
        .iter()
        .zip(post_lines.iter())
        .take_while(|(a, b)| a == b)
        .count();
    let mut suffix = {
        let max = pre_lines.len().min(post_lines.len()) - prefix;
        pre_lines
            .iter()
            .rev()
            .zip(post_lines.iter().rev())
            .take_while(|(a, b)| a == b)
            .count()
            .min(max)
    };

    // `split_lines` dropped the newlines, so a last line that differs only in its newline compares
    // equal here. It has to count as changed. A hunk with no changed line is a corrupt patch to
    // `git apply`.
    if pre_nl != post_nl {
        suffix = 0;
        prefix = prefix.min(pre_lines.len().min(post_lines.len()).saturating_sub(1));
    }

    let start = prefix.saturating_sub(CONTEXT);
    let pre_end = (pre_lines.len() - suffix + CONTEXT).min(pre_lines.len());
    let post_end = (post_lines.len() - suffix + CONTEXT).min(post_lines.len());
    let pre_count = pre_end - start;
    let post_count = post_end - start;

    // An empty side is numbered 0 and not 1, since the hunk sits before `start`.
    let pre_start = if pre_count == 0 { start } else { start + 1 };
    let post_start = if post_count == 0 { start } else { start + 1 };

    let mut out = format!("--- a/{path}\n+++ b/{path}\n");
    out.push_str(&format!(
        "@@ -{pre_start},{pre_count} +{post_start},{post_count} @@\n"
    ));

    // The marker belongs to the last line of the file, which the hunk does not always reach.
    let mut emit = |sign: char, line: &str, is_last_of: Option<bool>| {
        out.push(sign);
        out.push_str(line);
        out.push('\n');
        if is_last_of == Some(false) {
            out.push_str("\\ No newline at end of file\n");
        }
    };

    for (i, line) in pre_lines[start..prefix].iter().enumerate() {
        let idx = start + i;
        // A leading context line is shared, so it is the last line of both or of neither.
        let last = (idx + 1 == pre_lines.len()).then_some(pre_nl);
        emit(' ', line, last);
    }
    for (i, line) in pre_lines[prefix..pre_lines.len() - suffix]
        .iter()
        .enumerate()
    {
        let idx = prefix + i;
        let last = (idx + 1 == pre_lines.len()).then_some(pre_nl);
        emit('-', line, last);
    }
    for (i, line) in post_lines[prefix..post_lines.len() - suffix]
        .iter()
        .enumerate()
    {
        let idx = prefix + i;
        let last = (idx + 1 == post_lines.len()).then_some(post_nl);
        emit('+', line, last);
    }
    for (i, line) in pre_lines[pre_lines.len() - suffix..pre_end]
        .iter()
        .enumerate()
    {
        let idx = pre_lines.len() - suffix + i;
        let last = (idx + 1 == pre_lines.len()).then_some(pre_nl);
        emit(' ', line, last);
    }

    Some(out)
}

/// What a restore may do with the target, by comparing its content with the record.
#[derive(Debug, PartialEq, Eq)]
pub enum RestoreVerdict {
    /// The file holds exactly the recorded mutant, so writing the pre-image back removes nothing but
    /// the mutation.
    Safe,
    /// The file holds the pre-image, as after a run killed before it wrote the mutant. Nothing is left
    /// to undo.
    AlreadyRestored,
    /// The file holds something else, such as an edit saved meanwhile. Writing the pre-image back would
    /// lose it.
    FileChanged,
}

/// Compares the target's content with the recorded mutant and pre-image. Overwrite the target only on
/// [`RestoreVerdict::Safe`].
pub fn restore_verdict(current: &str, recorded_mutant: &str, recorded_pre: &str) -> RestoreVerdict {
    if current == recorded_mutant {
        RestoreVerdict::Safe
    } else if current == recorded_pre {
        RestoreVerdict::AlreadyRestored
    } else {
        RestoreVerdict::FileChanged
    }
}

/// The recovery record of one run, in a directory of its own. [`Record::claim`] takes the directory,
/// and [`Record::write`] puts the pre-image, the mutant and the mutation's patch into it.
pub struct Record {
    /// The directory that holds the record's files: `owner-pid`, `pre-image`, `mutant`, `manifest`, and
    /// `mutation.patch` when there is a patch to record. A run of this crate adds `root`, the root of
    /// the project, and the mark `writing` while it writes the target, which stays when that write
    /// fails. While a `--patch` run plans its mutant there is also a directory, which is no part of the
    /// record.
    pub dir: PathBuf,
}

/// A record read back from disk.
pub struct Recorded {
    /// The mutated file's path, relative to the project's root.
    pub target: String,
    /// The target's content before the mutation, which a restore writes back.
    pub pre_image: String,
    /// The content the run wrote over the target, which a restore compares the file with.
    pub mutant: String,
    /// The mutation as a unified diff, for a reversal by hand. `None` when the record holds no
    /// `mutation.patch`, or holds one that cannot be read as text.
    pub patch: Option<String>,
}

impl Record {
    /// The record whose directory is `dir`. It touches no file: the directory need not exist.
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Record { dir: dir.into() }
    }

    /// The directory inside the claim where a `--patch` run plans its mutant. No file of the record may
    /// take this name.
    pub(crate) fn scratch(&self) -> PathBuf {
        self.dir.join("scratch")
    }

    /// Whether the three files that a restore needs are there: the pre-image, the mutant and the
    /// manifest. What a run left when it was killed before [`Record::write`] reached the manifest does
    /// not count.
    pub fn exists(&self) -> bool {
        self.dir.join("manifest").is_file()
            && self.dir.join("pre-image").is_file()
            && self.dir.join("mutant").is_file()
    }

    /// Whether the directory is there, complete or not. Even without a complete record in it, it blocks
    /// the next [`Record::claim`].
    pub fn claimed(&self) -> bool {
        self.dir.exists()
    }

    /// Takes the directory for this run, or fails when it is taken. Of two runs that try at the same
    /// time, exactly one succeeds.
    ///
    /// Asking [`Record::exists`] first and then writing is no substitute. Two runs can both pass that
    /// question and mix their files, and a restore can then write the original of one into the file of
    /// the other.
    ///
    /// # Errors
    ///
    /// When the parent of `dir` cannot be created; when `dir` cannot be created, among them when
    /// it already exists, with the kind [`io::ErrorKind::AlreadyExists`], since another run's
    /// claim or a stale record stands there; or when the `owner-pid` file cannot be written. A
    /// failure after `dir` is created leaves it in place, so [`Record::claimed`] then answers
    /// true.
    pub fn claim(&self) -> io::Result<()> {
        if let Some(parent) = self.dir.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(&self.dir)?;
        // By this `restore` tells a run that is still going from one that crashed.
        fs::write(self.dir.join("owner-pid"), std::process::id().to_string())?;
        Ok(())
    }

    /// Whether the run that claimed this record is still going. A restore would then change the file
    /// under its command, and its verdict would be about unmutated code. The calling process does not
    /// count as such a run, and an owner that cannot be read does not either.
    pub fn owner_is_alive(&self) -> bool {
        fs::read_to_string(self.dir.join("owner-pid"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .is_some_and(|pid| pid != std::process::id() && process_is_alive(pid))
    }

    /// Writes the record. Call it before you change the target, so that a run killed at any later
    /// moment leaves the pre-image on disk.
    ///
    /// `dir` must exist, as after [`Record::claim`]. A `None` `patch` removes a `mutation.patch`
    /// already there, and a failure of that removal is ignored.
    ///
    /// # Errors
    ///
    /// When one of `pre-image`, `mutant`, `mutation.patch` or `manifest` cannot be written, in that
    /// order. The write stops at that file and leaves those written before it.
    pub fn write(
        &self,
        target: &str,
        pre_image: &str,
        mutant: &str,
        patch: Option<&str>,
    ) -> io::Result<()> {
        fs::write(self.dir.join("pre-image"), pre_image)?;
        fs::write(self.dir.join("mutant"), mutant)?;
        match patch {
            Some(p) => fs::write(self.dir.join("mutation.patch"), p)?,
            None => {
                let _ = fs::remove_file(self.dir.join("mutation.patch"));
            }
        }
        // The manifest goes last. `exists` sees only that a file is there, and this order makes the
        // others complete by then. No test would notice another order.
        fs::write(self.dir.join("manifest"), target)?;
        Ok(())
    }

    /// Writes `content` over the recorded target. While that is under way, and after it failed, the
    /// record holds a mark, since the file can then hold only the first part of `content`.
    pub(crate) fn write_target(&self, target: &Path, content: &str) -> io::Result<()> {
        let mark = self.dir.join("writing");
        // Without the mark a failed write can still be repaired by hand.
        let _ = fs::write(&mark, "");
        // Never a rename of a copy. That can bring an old time back, and Cargo then goes on running the
        // mutant, per `grounding@knowledge-architect@rebuild-by-time`.
        fs::write(target, content)?;
        let _ = fs::remove_file(&mark);
        Ok(())
    }

    /// Whether `current` is what a write of this tool left unfinished: the first part of the
    /// original or of the mutant. Without the mark it is somebody's edit that removed the end.
    pub(crate) fn left_unfinished(&self, current: &[u8], recorded: &Recorded) -> bool {
        self.dir.join("writing").exists()
            && [&recorded.pre_image, &recorded.mutant]
                .iter()
                .any(|whole| whole.as_bytes().starts_with(current))
    }

    /// Reads the record back from `dir`.
    ///
    /// # Errors
    ///
    /// When `manifest`, `pre-image` or `mutant` cannot be read as UTF-8 text, as when the record is
    /// incomplete. A `mutation.patch` that cannot be read is no error: [`Recorded::patch`] is then
    /// `None`.
    pub fn read(&self) -> io::Result<Recorded> {
        Ok(Recorded {
            target: fs::read_to_string(self.dir.join("manifest"))?,
            pre_image: fs::read_to_string(self.dir.join("pre-image"))?,
            mutant: fs::read_to_string(self.dir.join("mutant"))?,
            patch: fs::read_to_string(self.dir.join("mutation.patch")).ok(),
        })
    }

    /// Removes the record with everything in it. It can hold the only copy of the target's original
    /// content, so call this once the target holds that again, or when the target was never written.
    ///
    /// # Errors
    ///
    /// When `dir` exists and cannot be removed with all its content. An absent `dir` is no error.
    pub fn clear(&self) -> io::Result<()> {
        if self.dir.exists() {
            fs::remove_dir_all(&self.dir)?;
        }
        Ok(())
    }
}

/// The directory of the recovery record, `knowledge-architect-mutate` in the git directory of the
/// repository that holds `root`. Each worktree has its own, and neither `cargo clean` nor `git clean`
/// reaches it. `None` when git cannot answer, as outside a repository.
pub fn record_dir(root: &Path) -> Option<PathBuf> {
    // `MUTATE_RECORD` of `path@worktree-pool@src/lib.rs` repeats the name, so that a slot's next holder
    // does not inherit a record. A test there compares the two by reading this source, so leave the
    // name on one line with `--git-path`.
    let path = git_answer(
        root,
        &["rev-parse", "--git-path", "knowledge-architect-mutate"],
    )?;
    // git answers relative to the directory it ran in, unless the git directory is elsewhere.
    Some(root.join(path))
}

/// The variables by which git takes another repository than that of its working directory, dropped as
/// in `design@git@repository-variables-dropped`. Edit the copy in `path@git@src/invocation.rs` too.
/// `issue@git@tools-run-git-past-the-wrapper` says why there are two.
pub(crate) const REPOSITORY_VARIABLES: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// What git prints about the repository that holds `root`, whichever repository the environment
/// names. `None` where it cannot answer.
pub(crate) fn git_answer(root: &Path, args: &[&str]) -> Option<String> {
    let mut command = Command::new("git");
    command.args(args).current_dir(root);
    for variable in REPOSITORY_VARIABLES {
        command.env_remove(variable);
    }
    let out = command.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    Some(text.trim_end_matches(['\n', '\r']).to_string())
}

/// Whether a process with this pid is running. `/proc` answers on Linux, and `kill -0` elsewhere. Where
/// it cannot be asked, the process reads as gone, which permits a restore. Known wrong answers are in
/// `issue@mutate@a-run-s-liveness-is-read-wrongly-outside-linux`.
fn process_is_alive(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        return Path::new(&format!("/proc/{pid}")).exists();
    }
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether `file` may be mutated: a regular file of the project at `root`, reached without a symlink.
/// Returns its path, `root` joined with `file`.
///
/// The restore writes to the same path later. An absolute path or one with `..` would take it out of
/// the project, and through a symlink it would overwrite whatever lies at the other end.
///
/// # Errors
///
/// A message for the user, naming `file`, when it is absolute; when one of its components is `..`
/// or `.git`; when `root` joined with any prefix of it, the whole path included, is a symlink; when
/// it names something that is not a regular file; or when its metadata cannot be read, as when it
/// does not exist. Nothing under `root` is written.
pub fn target_is_mutable(root: &Path, file: &str) -> Result<PathBuf, String> {
    let rel = Path::new(file);
    if rel.is_absolute() {
        return Err(format!(
            "{file} is an absolute path; --file is relative to the project's root"
        ));
    }
    if rel.components().any(|c| c.as_os_str() == "..") {
        return Err(format!(
            "{file} leaves the project; --file may not contain `..`"
        ));
    }
    // The record lives in the git directory, so a target there could hide the record from the
    // recovery that has to find it.
    if rel.components().any(|c| c.as_os_str() == ".git") {
        return Err(format!(
            "{file} is inside the git directory; --file names a file of the working tree"
        ));
    }
    // Every component, since a symlinked directory on the way takes the restore out of the project
    // too.
    let mut walked = root.to_path_buf();
    for component in rel.components() {
        walked.push(component);
        if fs::symlink_metadata(&walked).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(format!(
                "{file} goes through a symlink; a restore would write through it and out of the \
                 project"
            ));
        }
    }
    let target = root.join(rel);
    match fs::symlink_metadata(&target) {
        Ok(m) if m.is_file() => Ok(target),
        // A FIFO or a device would block the read, or take a write that no restore undoes.
        Ok(_) => Err(format!("{file} is not a regular file")),
        Err(e) => Err(format!("cannot stat {file}: {e}")),
    }
}
