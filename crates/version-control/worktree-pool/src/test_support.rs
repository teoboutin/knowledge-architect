//! A small repository for the tests of this crate, and the takes they run in it.
//!
//! Run Git through `git` of the `git` library, which drops the variables that name another
//! repository and your own ignore file. The repository sets the identity, signing and hooks itself,
//! so that your settings do not matter, per
//! `design@knowledge-architect@tests-apart-from-the-callers-git`.

use crate::agent::parse_agent;
use crate::lease::Holder;
use crate::prune::PruneArgs;
use crate::take::{take_slots, TakeArgs, Taken};
use knowledge_architect_git::{
    commit_of, git, git_path, unlock_worktree, worktree_lock_holder, ObjectId,
};
use std::path::{Path, PathBuf};

/// 2026-12-05 10:15:30 UTC, when the tests take place.
pub(crate) const NOW: u64 = 1_796_465_730;

/// The rule for the pool alone, for a test in which `target/` is not ignored.
pub(crate) const WORKTREES_ONLY: &str = "/.knowledge-architect/worktrees/\n";
pub(crate) const BOTH_RULES: &str = "/.knowledge-architect/worktrees/\n/target/\n";

/// A repository that is deleted when dropped.
pub(crate) struct Repo {
    scratch: tempfile::TempDir,
}

impl Repo {
    /// A repository whose first commit holds both ignore rules and a README.
    pub(crate) fn new(tag: &str) -> Repo {
        Repo::with_files(tag, &[(".gitignore", BOTH_RULES), ("README.md", "# R\n")])
    }

    /// A repository whose first commit holds `files`. If there is no `.gitignore` at the top among
    /// them, one with the rule for the pool is added.
    pub(crate) fn with_files(tag: &str, files: &[(&str, &str)]) -> Repo {
        let scratch = tempfile::TempDir::with_prefix(format!("klarch-worktree-pool-{tag}-"))
            .expect("a scratch directory");
        let repo = Repo { scratch };
        let root = repo.root();
        let hooks = root.join(".git").join("no-hooks");
        let hooks = hooks.to_str().expect("a UTF-8 path");
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
            vec!["config", "commit.gpgsign", "false"],
            vec!["config", "core.hooksPath", hooks],
            // GitHub's Windows machines have `core.autocrlf` set to `true`, which would change the
            // files.
            vec!["config", "core.autocrlf", "false"],
            // Git for Windows often sets this to `false`, and then checks out a link as a plain file.
            vec!["config", "core.symlinks", "true"],
        ] {
            git(&root).args(args).output().expect("a repository");
        }
        if !files.iter().any(|(path, _)| *path == ".gitignore") {
            write(&root, ".gitignore", WORKTREES_ONLY);
        }
        repo.commit_files(files, "the first commit");
        repo
    }

    pub(crate) fn root(&self) -> PathBuf {
        self.scratch.path().to_path_buf()
    }

    pub(crate) fn head(&self) -> ObjectId {
        commit_of(&self.root(), "HEAD").expect("HEAD")
    }

    /// `<common>/klarch`.
    pub(crate) fn pool_dir(&self) -> PathBuf {
        self.root().join(".git").join("klarch")
    }

    /// The pool's directory as Git spells it, since the temporary directory can be reached through
    /// a link.
    pub(crate) fn working_dir(&self) -> PathBuf {
        knowledge_architect_git::top_level(&self.root())
            .expect("top level")
            .expect("a worktree")
            .join(".knowledge-architect/worktrees")
    }

    /// Write `files`, commit everything, and return the commit's id.
    pub(crate) fn commit_files(&self, files: &[(&str, &str)], message: &str) -> ObjectId {
        let root = self.root();
        for (rel, text) in files {
            write(&root, rel, text);
        }
        git(&root).args(["add", "-A"]).output().expect("staged");
        git(&root)
            .args(["commit", "-q", "--allow-empty", "-m", message])
            .output()
            .expect("a commit");
        self.head()
    }

    pub(crate) fn args(&self, agents: &[&str], at: Option<&ObjectId>) -> TakeArgs {
        TakeArgs {
            agents: agents
                .iter()
                .map(|a| parse_agent(a).expect("an agent"))
                .collect(),
            at: at.map(ObjectId::to_string),
        }
    }

    pub(crate) fn take(&self, agents: &[&str], now: u64) -> Result<Taken, String> {
        self.take_warned(agents, now, &mut Vec::new())
    }

    pub(crate) fn take_warned(
        &self,
        agents: &[&str],
        now: u64,
        warnings: &mut Vec<String>,
    ) -> Result<Taken, String> {
        take_slots(&self.root(), &self.args(agents, None), now, warnings)
    }

    pub(crate) fn take_at(
        &self,
        agents: &[&str],
        at: &ObjectId,
        now: u64,
    ) -> Result<Taken, String> {
        take_slots(
            &self.root(),
            &self.args(agents, Some(at)),
            now,
            &mut Vec::new(),
        )
    }

    /// End the leases of `taken` by removing the lock files. The state and the record get no
    /// release time, which `release` would write.
    pub(crate) fn release_all(&self, taken: &Taken) {
        for s in &taken.slots {
            unlock_worktree(&s.path).expect("unlocked");
        }
    }
}

/// Install `body` as the `post-checkout` hook. Git calls it when it makes a worktree and again when
/// a take resets the slot. Only in the second call are the old and the new HEAD, `$1` and `$2`, the
/// same. A test uses that to change a slot after its creation was checked. Git for Windows runs the
/// script too, with a shell of its own.
pub(crate) fn checkout_hook(repo: &Repo, body: &str) {
    let hooks = repo.root().join(".git/no-hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("post-checkout");
    std::fs::write(&hook, format!("#!/bin/sh\nset -e\n{body}\n")).unwrap();
    // Git for Windows asks for no permission to run it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

// Two copies of the helpers that each package whose tests make a link holds, per
// `design@knowledge-architect@platform-skips`. Windows tells a link to a file from one to a
// directory, and follows no relative one whose target holds `/`.
/// Make `link` a symbolic link to the file `target`.
#[track_caller]
pub(crate) fn link_file(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(target, link);
    made.expect("a symbolic link");
}

/// Make `link` a symbolic link to the directory `target`.
#[track_caller]
pub(crate) fn link_dir(target: impl AsRef<Path>, link: impl AsRef<Path>) {
    let target: PathBuf = target.as_ref().components().collect();
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.expect("a symbolic link");
}

/// A prune with an age and no option.
pub(crate) fn unused_for(days: u64) -> PruneArgs {
    PruneArgs {
        unused_for_days: days,
        slots_only: false,
        dry_run: false,
    }
}

pub(crate) fn slot_numbers(taken: &Taken) -> Vec<u32> {
    taken.slots.iter().map(|s| s.slot).collect()
}

/// Who holds the slot at `path`, asked without the code under test.
pub(crate) fn holder(path: &Path) -> Option<Holder> {
    worktree_lock_holder(path)
        .expect("the lease")
        .and_then(|text| Holder::parse(&text))
}

/// The names in the directory `path`, sorted.
pub(crate) fn dir_names(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(path)
        .expect("a directory")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Call `run` while `paths` have the permissions `mode`, which must not allow to write. `None` if the tests run as root, who can write all the same, so that there is nothing to test.
/// Windows has no Unix mode bits, per `design@knowledge-architect@platform-skips`.
#[cfg(unix)]
pub(crate) fn with_mode<T>(mode: u32, paths: &[&Path], run: impl FnOnce() -> T) -> Option<T> {
    use std::os::unix::fs::PermissionsExt;
    // Given back also when an assertion fails, or the directory of the test could not be removed.
    struct Restore(Vec<(PathBuf, std::fs::Permissions)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            for (path, mode) in self.0.drain(..) {
                let _ = std::fs::set_permissions(path, mode);
            }
        }
    }
    let mut before = Restore(Vec::new());
    let mut root = false;
    for path in paths {
        let meta = path.metadata().expect("a path to protect");
        before.0.push((path.to_path_buf(), meta.permissions()));
        std::fs::set_permissions(path, PermissionsExt::from_mode(mode)).expect("a mode");
        let probe = path.join("probe");
        let file = if meta.is_dir() { &probe } else { *path };
        let mut options = std::fs::OpenOptions::new();
        root |= options.append(true).create(true).open(file).is_ok();
        let _ = std::fs::remove_file(&probe);
    }
    let result = run();
    (!root).then_some(result)
}

pub(crate) fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("its directory");
    std::fs::write(path, text).expect("a file");
}

/// Change the README in the slot at `path` and commit it on the detached HEAD, as an agent may. No
/// branch holds the commit. Returns its id.
pub(crate) fn commit_in(path: &Path, message: &str) -> ObjectId {
    write(path, "README.md", &format!("{message}\n"));
    git(path)
        .args(["commit", "-q", "-a", "-m", message])
        .output()
        .expect("a commit in the slot");
    commit_of(path, "HEAD").expect("HEAD")
}

/// Leave the record of a mutation run that was killed in the worktree at `path`, and return its
/// directory.
pub(crate) fn mutation_record(path: &Path) -> PathBuf {
    let record = git_path(path, crate::MUTATE_RECORD).expect("the record's path");
    write(&record, "pre-image", "the only copy\n");
    record
}

/// A program that somebody left at work in a directory. It is stopped when dropped. The pool finds
/// such programs in `/proc`, which Linux alone has, per
/// `design@knowledge-architect@platform-skips`.
#[cfg(target_os = "linux")]
pub(crate) struct Left(std::process::Child);

#[cfg(target_os = "linux")]
impl Left {
    pub(crate) fn in_dir(dir: &Path) -> Left {
        let sleep = std::process::Command::new("sleep")
            .arg("300")
            .current_dir(dir)
            .spawn();
        Left(sleep.expect("a program"))
    }

    /// How a message names it.
    pub(crate) fn shown(&self) -> String {
        format!("\n  {}  sleep 300", self.0.id())
    }
}

#[cfg(target_os = "linux")]
impl Drop for Left {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
