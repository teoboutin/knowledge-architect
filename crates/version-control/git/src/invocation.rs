//! Starts git for the whole library. The other modules build an [`Invocation`] and read its answer
//! with the functions at the end of this file. A setting that every call needs belongs in
//! `Invocation::run`, per `design@git@one-tested-way-to-use-git`.
//!
//! Git runs in the directory it is given. Listings of paths ask for `-z`, without which git quotes
//! unusual names, per `design@git@a-path-is-bytes`. Check from where a command names its paths:
//! `ls-files` does it from that directory, but `git log`, `git status --porcelain` and `diff-tree`
//! from the top of the repository.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// One git call, built with [`git`] and run with [`Invocation::output`].
pub struct Invocation {
    root: PathBuf,
    args: Vec<OsString>,
    stdin: Option<Vec<u8>>,
    /// Set after the removed variables, so a value here wins.
    env: Vec<(OsString, OsString)>,
    /// Exit codes that are answers. `git check-ignore` exits 1 for "none of these".
    accept: Vec<i32>,
}

/// The variables that would make git work on another repository than the one around its working
/// directory. Every call removes them, per `design@git@repository-variables-dropped`. The gates
/// remove them too, from this list. `mutate` keeps a copy of the list in
/// `path@mutate@src/harness.rs`, so change both.
///
/// This is not all of `git rev-parse --local-env-vars`. `GIT_INDEX_FILE` stays on purpose, per
/// `design@git@index-file-variable-kept`, and so do the variables that hold configuration.
pub const REPOSITORY_VARIABLES: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// The variables that change how git reads a path given to it, per `git help git`. A hook gets one
/// from `git --literal-pathspecs commit`.
const PATHSPEC_VARIABLES: [&str; 4] = [
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// A git call in the directory `root`, with no arguments yet.
pub fn git(root: &Path) -> Invocation {
    Invocation {
        root: root.to_path_buf(),
        args: Vec::new(),
        stdin: None,
        env: Vec::new(),
        accept: vec![0],
    }
}

impl Invocation {
    /// Add arguments after those already given.
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.args
            .extend(args.into_iter().map(|a| a.as_ref().to_os_string()));
        self
    }

    pub(crate) fn stdin(mut self, bytes: Vec<u8>) -> Self {
        self.stdin = Some(bytes);
        self
    }

    /// Set an environment variable for this call alone.
    pub(crate) fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Treat this exit code as an answer too, beside 0. [`Invocation::output`] does not tell which
    /// of them came.
    pub fn accept(mut self, code: i32) -> Self {
        self.accept.push(code);
        self
    }

    /// Run git and give back its stdout. A failure is never an empty answer, per
    /// `design@git@failed-git-is-an-error`.
    ///
    /// # Errors
    ///
    /// - Git cannot start. The error says whether git is missing from the `PATH`, or gives the
    ///   command, the directory and the system's reason.
    /// - Git exits with a code that [`Invocation::accept`] does not name, or a signal ends it. The
    ///   error gives the command, the directory and git's stderr, or the exit status where stderr
    ///   is empty.
    /// - Waiting for git fails, or writing its input fails for another reason than git closing it.
    ///
    /// # Panics
    ///
    /// When the system cannot create the thread that writes git's input. Only functions of this
    /// crate give a call input. Git is then neither waited for nor stopped.
    pub fn output(self) -> io::Result<Vec<u8>> {
        self.run().map(|(_, stdout)| stdout)
    }

    /// Run git and give back which accepted exit code came.
    pub(crate) fn code(self) -> io::Result<i32> {
        self.run().map(|(code, _)| code)
    }

    /// Run git and give back which accepted exit code came, with stdout.
    pub(crate) fn code_and_output(self) -> io::Result<(i32, Vec<u8>)> {
        self.run()
    }

    fn run(self) -> io::Result<(i32, Vec<u8>)> {
        let shown = self.shown();
        let mut command = Command::new("git");
        command
            .current_dir(&self.root)
            // A line in the user's own ignore file would take a document out of the checks on one
            // machine alone, per `design@git@per-user-ignore-file-pinned`.
            .args(["-c", "core.excludesFile=/dev/null"])
            .args(&self.args);
        // `GIT_INDEX_FILE` stays. A pre-commit hook needs it to read the index its commit records,
        // per `design@git@index-file-variable-kept`.
        for variable in REPOSITORY_VARIABLES.iter().chain(&PATHSPEC_VARIABLES) {
            command.env_remove(variable);
        }
        command
            .envs(self.env.iter().map(|(k, v)| (k, v)))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(if self.stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            });
        let mut child = command.spawn().map_err(|e| {
            // A missing working directory gives `NotFound` as well, and must not be reported as a
            // missing git.
            if e.kind() == io::ErrorKind::NotFound && self.root.is_dir() {
                io::Error::other(format!(
                    "git is not on the PATH, and this tool reads the tree through git: \
                     `{shown}` in {} could not start. Install git, or run where it is reachable.",
                    self.root.display()
                ))
            } else {
                io::Error::other(format!(
                    "`{shown}` could not start in {}: {e}",
                    self.root.display()
                ))
            }
        })?;
        // A thread writes the input while this one reads. Git can answer before it has read
        // everything, as `check-ignore` does. Each pipe holds 64KB, so with one thread both sides
        // would wait for the other forever once the answers pass that. The thread drops the pipe
        // when it ends, which tells git that the input is complete.
        let writer = self.stdin.map(|bytes| {
            let mut pipe = child.stdin.take().expect("a piped stdin");
            std::thread::spawn(move || {
                use std::io::Write;
                match pipe.write_all(&bytes) {
                    // Git stopped reading. Its exit code says why.
                    Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                    other => other,
                }
            })
        });
        let out = child.wait_with_output()?;
        if let Some(writer) = writer {
            writer
                .join()
                .map_err(|_| io::Error::other(format!("`{shown}`: the input writer panicked")))??;
        }
        let code = out.status.code().unwrap_or(-1);
        if !self.accept.contains(&code) {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let reason = if stderr.is_empty() {
                format!("exit status {code}")
            } else {
                stderr
            };
            return Err(io::Error::other(format!(
                "`{shown}` failed in {}: {reason}",
                self.root.display()
            )));
        }
        Ok((code, out.stdout))
    }

    /// Run git and read stdout as a list of paths separated by NUL.
    pub(crate) fn paths(self) -> io::Result<Vec<PathBuf>> {
        Ok(nul_paths(&self.output()?))
    }

    /// The command as error messages show it. It leaves out the setting that every call carries.
    fn shown(&self) -> String {
        let mut out = String::from("git");
        for arg in &self.args {
            out.push(' ');
            out.push_str(&arg.to_string_lossy());
        }
        out
    }
}

/// The fields of `-z` output. Empty ones are dropped, so do not use it where an empty field means
/// something, as in the records of `check-ignore --verbose`.
pub(crate) fn nul_separated(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split(|b| *b == 0).filter(|s| !s.is_empty()).collect()
}

fn nul_paths(bytes: &[u8]) -> Vec<PathBuf> {
    nul_separated(bytes).into_iter().map(as_path).collect()
}

#[cfg(unix)]
pub(crate) fn as_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(OsStr::from_bytes(bytes))
}

/// A path is text here, so a name that is not UTF-8 loses its bytes and no longer matches the file,
/// per `issue@git@paths-are-decoded-outside-the-listings`.
#[cfg(not(unix))]
pub(crate) fn as_path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

/// The same as text, for output that repeats what this tool wrote, which is UTF-8. Do not read the
/// names of files with it.
pub(crate) fn nul_strings(bytes: &[u8]) -> Vec<String> {
    nul_separated(bytes)
        .into_iter()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .collect()
}

/// A path as the bytes git uses for it.
#[cfg(unix)]
pub(crate) fn path_bytes(path: &Path) -> Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt;
    Cow::Borrowed(path.as_os_str().as_bytes())
}

/// A path as the bytes git uses for it. One that is not UTF-8 is lost, as in `as_path`.
#[cfg(not(unix))]
pub(crate) fn path_bytes(path: &Path) -> Cow<'_, [u8]> {
    Cow::Owned(named(path).into_bytes())
}

/// A path as git spells it. Bytes that are not UTF-8 are replaced.
pub(crate) fn named(path: &Path) -> String {
    named_to_git(&path.to_string_lossy(), cfg!(windows))
}

/// Git separates segments with `/` everywhere, and refuses `\` in the index on Windows, per
/// `design@git@a-path-is-bytes`. On the other systems `\` can be part of a name and stays. A name
/// with `\` that was committed there is mistaken for another path on Windows, per
/// `issue@git@paths-are-decoded-outside-the-listings`.
fn named_to_git(text: &str, windows: bool) -> String {
    if windows {
        text.replace('\\', "/")
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::listing::{entries, ignored};

    #[test]
    fn a_path_is_named_to_git_with_slashes_on_windows_and_as_it_is_elsewhere() {
        let mixed = r"docs\design/a b\é.md";
        assert_eq!(named_to_git(mixed, true), "docs/design/a b/é.md");
        assert_eq!(named_to_git(mixed, false), mixed);
        assert_eq!(named_to_git("docs/a.md", true), "docs/a.md");
        assert_eq!(named_to_git("", true), "");
        // Each system checks its own half here.
        let here = if cfg!(windows) {
            "docs/design/a b/é.md"
        } else {
            mixed
        };
        assert_eq!(named(Path::new(mixed)), here);
    }

    #[test]
    fn a_nul_list_drops_the_trailing_separator_and_keeps_every_name() {
        // Every entry ends with NUL. An empty name after the last one would stand for the project
        // root.
        assert_eq!(
            nul_paths(b"a.md\0b/c.rs\0"),
            vec![PathBuf::from("a.md"), PathBuf::from("b/c.rs")]
        );
        assert_eq!(nul_paths(b""), Vec::<PathBuf>::new());
        assert_eq!(nul_paths(b"\0"), Vec::<PathBuf>::new());
    }

    // Windows refuses such a name, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf_eight_is_carried_as_bytes() {
        // Decoded, the name would match nothing on disk, and the file would leave every check
        // without a finding.
        {
            use std::os::unix::ffi::OsStrExt;
            let found = nul_paths(b"notes/re\xffadme.txt\0plain.md\0");
            assert_eq!(found.len(), 2);
            assert_eq!(
                found[0].as_os_str().as_bytes(),
                b"notes/re\xffadme.txt",
                "the byte survives the round trip"
            );
            assert_eq!(found[1], PathBuf::from("plain.md"));
        }
    }

    #[test]
    fn a_directory_outside_a_worktree_is_an_error_carrying_gits_own_reason() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-nonrepo-").expect("a scratch directory");
        let dir = scratch.path();
        // Git's own words are checked, since a caller needs them to find the cause.
        let e = entries(dir).expect_err("not a worktree").to_string();
        assert!(e.contains("ls-files"), "{e}");
        assert!(e.to_lowercase().contains("not a git repository"), "{e}");
    }

    #[test]
    fn a_batch_larger_than_a_pipe_buffer_does_not_deadlock() {
        // Without its own thread for the input, this call never returns. The timeout turns that
        // into a failure. The answers must pass the 64KB a pipe holds, so do not reduce the count
        // much.
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-batch-").expect("a scratch directory");
        let dir = scratch.path();
        assert!(git(dir).args(["init", "-q"]).output().is_ok_and(|_| true));
        std::fs::write(dir.join(".gitignore"), "*.gen\n").expect("an ignore rule");
        let count = 50_000;
        let queries: Vec<String> = (0..count).map(|i| format!("f{i}.gen")).collect();
        let (tx, rx) = std::sync::mpsc::channel();
        let probe = dir.to_path_buf();
        std::thread::spawn(move || {
            let _ = tx.send(ignored(&probe, &queries).map(|s| s.len()));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(60)) {
            Ok(Ok(found)) => assert_eq!(found, count),
            Ok(Err(e)) => panic!("{e}"),
            Err(_) => panic!("the batch never returned"),
        }
    }

    /// An empty repository that can commit, removed when dropped. `core.autocrlf` is off because
    /// the Windows machines of GitHub turn it on, and a checked-out file would then differ from the
    /// bytes committed. With `core.ignoreStat` on, git would miss later edits of a file.
    pub(crate) fn scratch_repository(tag: &str) -> tempfile::TempDir {
        let scratch = tempfile::TempDir::with_prefix(format!("klarch-git-{tag}-"))
            .expect("a scratch directory");
        let repo = scratch.path();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
            vec!["config", "core.autocrlf", "false"],
            vec!["config", "core.ignoreStat", "false"],
        ] {
            git(repo).args(args).output().expect("a repository");
        }
        scratch
    }

    /// As [`scratch_repository`], on the branch `main`, with signing off and no hooks, since a
    /// user's own would run in a test that commits, per
    /// `design@knowledge-architect@tests-apart-from-the-callers-git`.
    pub(crate) fn isolated_repository(tag: &str) -> tempfile::TempDir {
        let scratch = tempfile::TempDir::with_prefix(format!("klarch-git-{tag}-"))
            .expect("a scratch directory");
        let repo = scratch.path();
        let hooks = repo.join(".git").join("no-hooks");
        let hooks = hooks.to_str().expect("a UTF-8 path");
        for args in [
            vec!["init", "-q", "-b", "main"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
            vec!["config", "commit.gpgsign", "false"],
            vec!["config", "core.hooksPath", hooks],
            vec!["config", "core.autocrlf", "false"],
            vec!["config", "core.ignoreStat", "false"],
        ] {
            git(repo).args(args).output().expect("a repository");
        }
        scratch
    }

    /// Commit everything in the work tree, or an empty commit, and give its id.
    pub(crate) fn commit_all(repo: &Path, message: &str) -> crate::ObjectId {
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-q", "--allow-empty", "-m", message])
            .output()
            .expect("a commit");
        crate::ObjectId::from_hex(&crate::commit_of(repo, "HEAD").expect("HEAD")).expect("an id")
    }

    /// Store `bytes` as an object of `kind`, such as a commit with a chosen date or header.
    pub(crate) fn hash_raw(repo: &Path, kind: &str, bytes: &[u8]) -> crate::ObjectId {
        let file = repo.join(".git").join("klarch-raw-object");
        std::fs::write(&file, bytes).expect("the object's bytes");
        let out = git(repo)
            .args(["hash-object", "-t", kind, "-w"])
            .args([&file])
            .output()
            .expect("an object written");
        crate::ObjectId::from_hex(String::from_utf8_lossy(&out).trim()).expect("an id")
    }

    /// The number of objects stored, to show that a run wrote none.
    pub(crate) fn object_counts(repo: &Path) -> String {
        let out = git(repo)
            .args(["count-objects", "-v"])
            .output()
            .expect("the counts");
        String::from_utf8_lossy(&out)
            .lines()
            .filter(|l| l.starts_with("count:") || l.starts_with("in-pack:"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(crate) fn write(dir: &Path, rel: &str, text: &str) {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("its directory");
        std::fs::write(path, text).expect("a file");
    }
}
