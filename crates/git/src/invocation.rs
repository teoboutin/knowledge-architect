//! Every git invocation of the library is run by `Invocation::run`, in this module, per
//! `design@git@git-is-asked-through-invocation`: the operations of the other modules each build an
//! `Invocation`, and read its answer through the decoders and the path spellings they share here.
//!
//! **A git failure is an error carrying git's reason, never an empty answer**, for every
//! invocation a caller's verdict depends on, per `design@git@failed-git-is-an-error`.
//!
//! Every invocation runs with the directory it is given as its working directory, and every
//! listing asks for `-z` output, so the paths it returns are relative to that directory and hold
//! no escaping, per `design@git@a-path-is-bytes`.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// One git invocation, built up and run.
///
/// A builder rather than a function per call so that a new question — a revision list, a tree
/// listing, a commit message — is one more method chain here rather than one more place that
/// knows how to spawn a process and how to read its failure.
pub struct Invocation {
    root: PathBuf,
    args: Vec<OsString>,
    stdin: Option<Vec<u8>>,
    /// Environment variables set for this invocation alone.
    env: Vec<(OsString, OsString)>,
    /// Environment variables removed for this invocation alone.
    removed: Vec<OsString>,
    /// Exit codes that are answers rather than failures. `git check-ignore` exits 1 to say
    /// "none of these", which is a result and not an error.
    accept: Vec<i32>,
}

/// The variables that make git read another repository's files than the one it finds from its
/// working directory, removed from every invocation. They are the members of
/// `git rev-parse --local-env-vars` that select a repository, its work tree or its object store;
/// that list's other members, the configuration and the index among them, are kept.
const REPOSITORY_VARIABLES: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// A git invocation rooted at `root`, with nothing asked yet.
pub fn git(root: &Path) -> Invocation {
    Invocation {
        root: root.to_path_buf(),
        args: Vec::new(),
        stdin: None,
        env: Vec::new(),
        removed: Vec::new(),
        accept: vec![0],
    }
}

impl Invocation {
    /// Add arguments after the ones every invocation carries, in order.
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

    /// Set an environment variable for this invocation alone.
    pub(crate) fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Remove an environment variable for this invocation alone.
    pub(crate) fn env_remove(mut self, key: &str) -> Self {
        self.removed.push(key.into());
        self
    }

    /// Also treat this exit code as an answer.
    pub fn accept(mut self, code: i32) -> Self {
        self.accept.push(code);
        self
    }

    /// Run it, and give back stdout.
    ///
    /// The two failures a caller must be able to tell apart from an empty answer are named in
    /// the error: git is not there, or git refused. Both are an `Err`.
    ///
    /// # Errors
    ///
    /// - git cannot start: where the root is a directory and the system finds no git, the error
    ///   says git is not on the `PATH`; otherwise it names the command, the root and the system's
    ///   reason;
    /// - git exits with a code [`Invocation::accept`] does not name, or is ended by a signal: the
    ///   error names the command, the root and git's stderr, or the exit status where stderr is
    ///   empty;
    /// - waiting for git fails, or writing its input fails for another reason than git closing
    ///   it.
    ///
    /// # Panics
    ///
    /// When the invocation carries input for git's stdin, which only this crate's own functions
    /// give it, and the operating system cannot create the thread that writes it, as
    /// `std::thread::spawn` panics then; git is then neither waited for nor killed.
    pub fn output(self) -> io::Result<Vec<u8>> {
        self.run().map(|(_, stdout)| stdout)
    }

    /// Run it, and give back the exit code, which must be one [`Invocation::accept`] names.
    pub(crate) fn code(self) -> io::Result<i32> {
        self.run().map(|(code, _)| code)
    }

    /// Run it, and give back the exit code, which must be one [`Invocation::accept`] names, with
    /// stdout.
    pub(crate) fn code_and_output(self) -> io::Result<(i32, Vec<u8>)> {
        self.run()
    }

    /// The arguments it carries after the ones every invocation carries, in order: a test reads
    /// them from an invocation a private function builds unrun.
    #[cfg(test)]
    pub(crate) fn arguments(&self) -> &[OsString] {
        &self.args
    }

    fn run(self) -> io::Result<(i32, Vec<u8>)> {
        let shown = self.shown();
        let mut command = Command::new("git");
        command
            .current_dir(&self.root)
            // **The per-user ignore file is pinned away.** `core.excludesFile` lives in the
            // developer's home and is no part of the project, so honouring it would make the
            // walked set a property of the machine rather than of the commit: a line there
            // takes an untracked live document out of every check on one clone and not on
            // another. What still decides the walk is the tree's own ignore files and git's
            // per-clone exclude file, which git offers no way to pin, and that is what
            // `tripwire@model@walked-count-differs-between-machines` guards until
            // `issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes` adds
            // the check that reports what it removes. The decision is
            // `design@git@per-user-ignore-file-pinned`.
            .args(["-c", "core.excludesFile=/dev/null"])
            .args(&self.args);
        // **The repository is the one the project's directory lies in**, whatever the caller's
        // environment names, so a variable that points git at another repository's files is
        // removed. `GIT_INDEX_FILE` is kept: it names the index `git commit` records, and a
        // pre-commit hook gets it, as `.git/index` or as a lock file of the commit's own, so
        // `check --staged` in a hook judges the tree the commit records. The decisions are
        // `design@git@repository-variables-dropped` and `design@git@index-file-variable-kept`.
        for variable in REPOSITORY_VARIABLES {
            command.env_remove(variable);
        }
        for variable in &self.removed {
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
            // A missing working directory reports NotFound as readily as a missing binary
            // does, so the two are told apart before the message is written: "git is not on
            // the PATH" sent after a mistyped root is a message that costs a session.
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
        // **The input is written by a thread, and the parent goes straight to reading.** Both
        // pipes are 64KB deep, and `check-ignore` answers while it reads: over a batch whose
        // answers exceed that, git blocks writing its output while a parent still writing its
        // input blocks too, and neither ever moves. Measured at 50 000 queries, which is one
        // reference per line of a large document set. The pipe is dropped when the thread ends,
        // which is what lets git finish reading and exit.
        let writer = self.stdin.map(|bytes| {
            let mut pipe = child.stdin.take().expect("a piped stdin");
            std::thread::spawn(move || {
                use std::io::Write;
                match pipe.write_all(&bytes) {
                    // git stopped reading and is on its way out; its exit code is the answer.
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

    /// The same, with the output read as a NUL-separated list of project-relative paths.
    pub(crate) fn paths(self) -> io::Result<Vec<PathBuf>> {
        Ok(nul_paths(&self.output()?))
    }

    /// The command as an error message names it.
    ///
    /// The pinned configuration is left out: it is the same on every invocation and naming it
    /// in every message would bury the subcommand that failed.
    fn shown(&self) -> String {
        let mut out = String::from("git");
        for arg in &self.args {
            out.push(' ');
            out.push_str(&arg.to_string_lossy());
        }
        out
    }
}

/// Split `-z` output on NUL, dropping the empty tail the last separator leaves.
pub(crate) fn nul_separated(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split(|b| *b == 0).filter(|s| !s.is_empty()).collect()
}

/// The same, read as project-relative paths.
///
/// **A path is bytes, not text**, per `design@git@a-path-is-bytes`. A filename holding a byte
/// sequence that is not UTF-8 is legal on Unix and git reports it as it is under `-z`; decoding it lossily would
/// substitute a replacement character and produce a path nothing on disk answers to. The file
/// would then read as unreadable — or, where nothing reports that, leave every check while the
/// run stayed green, which is the failure `design@model@git-supplies-the-walk` exists against.
fn nul_paths(bytes: &[u8]) -> Vec<PathBuf> {
    nul_separated(bytes).into_iter().map(as_path).collect()
}

#[cfg(unix)]
pub(crate) fn as_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(OsStr::from_bytes(bytes))
}

/// Everywhere else a path is text, so a listed name is decoded as UTF-8. A name that is not UTF-8,
/// which an index can hold where the name was committed on Unix, is lost: it holds a replacement
/// character, and git answers no bytes for it; one that holds `\` is named back to git as another
/// file's on Windows. Both are `issue@git@paths-are-decoded-outside-the-listings`.
#[cfg(not(unix))]
pub(crate) fn as_path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

/// The same, read as text. Used only for `check-ignore`'s echo of spellings this tool wrote,
/// which came from documents and are therefore UTF-8 by construction.
pub(crate) fn nul_strings(bytes: &[u8]) -> Vec<String> {
    nul_separated(bytes)
        .into_iter()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .collect()
}

/// A path as the bytes git wrote, so a name no UTF-8 decoding accepts survives the round trip.
#[cfg(unix)]
pub(crate) fn path_bytes(path: &Path) -> Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt;
    Cow::Borrowed(path.as_os_str().as_bytes())
}

/// Everywhere else a path is text, spelled as git spells it.
#[cfg(not(unix))]
pub(crate) fn path_bytes(path: &Path) -> Cow<'_, [u8]> {
    Cow::Owned(named(path).into_bytes())
}

/// A project-relative path as git spells it, decoded where it is not UTF-8.
pub(crate) fn named(path: &Path) -> String {
    named_to_git(&path.to_string_lossy(), cfg!(windows))
}

/// A path's text as git spells it, on the system `windows` says. Git separates with `/` everywhere,
/// and refuses a `\` from `update-index --index-info` on Windows, where no name on disk holds one. A
/// listing there can give such a name, committed on another system, and this spells it as another
/// file's, per `issue@git@paths-are-decoded-outside-the-listings`. On the other systems `\` is a
/// character of a name, and the text stays byte for byte. The decision is
/// `design@git@paths-to-git-with-slashes`.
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

    /// The claim: a path is named to git with `/` on Windows, whichever separator it was built with,
    /// and byte for byte on every other system, where `\` is a character of a name. Mutation checked:
    /// the replacement removed; caught.
    #[test]
    fn a_path_is_named_to_git_with_slashes_on_windows_and_as_it_is_elsewhere() {
        let mixed = r"docs\design/a b\é.md";
        assert_eq!(named_to_git(mixed, true), "docs/design/a b/é.md");
        assert_eq!(named_to_git(mixed, false), mixed);
        assert_eq!(named_to_git("docs/a.md", true), "docs/a.md");
        assert_eq!(named_to_git("", true), "");
        // The spelling follows the system it runs on: each test machine shows its own half. Mutation
        // checked: `cfg!(windows)` of `named` made `true`; caught where `\` is a character of a name.
        let here = if cfg!(windows) {
            "docs/design/a b/é.md"
        } else {
            mixed
        };
        assert_eq!(named(Path::new(mixed)), here);
    }

    #[test]
    fn a_nul_list_drops_the_trailing_separator_and_keeps_every_name() {
        // `-z` terminates each entry, so the last byte is a separator and a naive split leaves
        // an empty name that resolves to the project root itself.
        assert_eq!(
            nul_paths(b"a.md\0b/c.rs\0"),
            vec![PathBuf::from("a.md"), PathBuf::from("b/c.rs")]
        );
        assert_eq!(nul_paths(b""), Vec::<PathBuf>::new());
        assert_eq!(nul_paths(b"\0"), Vec::<PathBuf>::new());
    }

    // Windows refuses such a name, per `design@knowledge-architect@platform-skips`; what the library
    // does of one that a listing gives there is
    // `issue@git@paths-are-decoded-outside-the-listings`.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf_eight_is_carried_as_bytes() {
        // A filename holding a byte no UTF-8 decoding accepts is legal here and git reports it
        // verbatim under `-z`. Decoded lossily it becomes a path nothing on disk answers to,
        // and the file leaves every check while the run stays green.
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
        // A temporary directory is not inside any worktree, so git refuses. The message is
        // git's own, because a reworded one goes stale against the version installed.
        let e = entries(dir).expect_err("not a worktree").to_string();
        assert!(e.contains("ls-files"), "{e}");
        assert!(e.to_lowercase().contains("not a git repository"), "{e}");
    }

    #[test]
    fn a_batch_larger_than_a_pipe_buffer_does_not_deadlock() {
        // Both pipes hold 64KB and `check-ignore` answers while it reads, so a parent that
        // writes the whole input before reading a byte of output stops moving as soon as the
        // answers pass that. Before the input was written by its own thread, this hung
        // forever; the recv timeout is what turns a hang into a failing test.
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

    /// A repository under the temporary directory, configured to commit, with nothing in it,
    /// removed when dropped. `core.autocrlf` is pinned off, so a checkout writes the bytes the
    /// commit holds whatever the user's configuration says: a Windows runner of GitHub sets it
    /// to `true` globally, and a test comparing a checked-out file then reads CRLF.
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

    /// A repository under the temporary directory on the branch `main`, with nothing in it,
    /// removed when dropped, whose own configuration sets the identity, `commit.gpgsign` off,
    /// `core.hooksPath` to a directory that holds no hook and `core.autocrlf` off, all through
    /// [`git`], so a machine's signing, hooks or line-ending conversion reach no test of the write
    /// side, per `issue@check@the-tests-read-the-machine-s-git-configuration`.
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

    /// Write every change of the work tree as a commit with `message`, and give its id.
    pub(crate) fn commit_all(repo: &Path, message: &str) -> crate::ObjectId {
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-q", "--allow-empty", "-m", message])
            .output()
            .expect("a commit");
        crate::ObjectId::from_hex(&crate::commit_of(repo, "HEAD").expect("HEAD")).expect("an id")
    }

    /// Write `bytes` as an object of `kind` by `git hash-object -t <kind> -w <file>`, arguments
    /// alone, so a commit with fixed dates, a raw header or any message is written with no input
    /// on stdin; give its id.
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

    /// The object store's counts, `git count-objects -v`, loose and packed: equal before and after
    /// a run that wrote no object.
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
