//! What the tests of this crate share: a scratch repository and the takes run over it.
//!
//! Every git command of a test runs through `git` of the `git` library, which pins the per-user
//! ignore file and drops the variables that name another repository, over a repository whose own
//! configuration sets the identity, `commit.gpgsign` off and `core.hooksPath` to a directory that
//! holds no hook, so a machine's global signing or hooks reach no test, per
//! `design@knowledge-architect@tests-apart-from-the-callers-git`.

use crate::agent::parse_agent;
use crate::lease::Holder;
use crate::prune::PruneArgs;
use crate::take::{take_slots, TakeArgs, Taken};
use knowledge_architect_git::{commit_of, git, git_path, unlock_worktree, worktree_lock_holder};
use std::path::{Path, PathBuf};

/// A time of the tests, 2026-12-05 10:15:30 UTC.
pub(crate) const NOW: u64 = 1_796_465_730;

/// Ignore just the shared working files when a fixture deliberately leaves target visible.
pub(crate) const WORKTREES_ONLY: &str = "/.knowledge-architect/worktrees/\n";
pub(crate) const BOTH_RULES: &str = "/.knowledge-architect/worktrees/\n/target/\n";

/// A scratch repository, removed when dropped.
pub(crate) struct Repo {
    scratch: tempfile::TempDir,
}

impl Repo {
    /// A repository whose first commit holds both ignore rules and a README.
    pub(crate) fn new(tag: &str) -> Repo {
        Repo::with_files(tag, &[(".gitignore", BOTH_RULES), ("README.md", "# R\n")])
    }

    /// A repository holding `files`. Supply the shared ignore rule where the caller gives no root `.gitignore`.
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
            // A checkout writes the commit's bytes whatever the user's configuration says: a
            // Windows runner of GitHub sets `core.autocrlf` to `true` globally.
            vec!["config", "core.autocrlf", "false"],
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

    pub(crate) fn head(&self) -> String {
        commit_of(&self.root(), "HEAD").expect("HEAD")
    }

    /// `<common>/klarch`.
    pub(crate) fn pool_dir(&self) -> PathBuf {
        self.root().join(".git").join("klarch")
    }

    /// The principal checkout as Git spells it, including where a temporary path is a symlink.
    pub(crate) fn working_dir(&self) -> PathBuf {
        knowledge_architect_git::top_level(&self.root())
            .expect("top level")
            .expect("a worktree")
            .join(".knowledge-architect/worktrees")
    }

    /// Write `files`, commit them, and give the commit's full object name.
    pub(crate) fn commit_files(&self, files: &[(&str, &str)], message: &str) -> String {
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

    pub(crate) fn args(&self, agents: &[&str], at: Option<&str>) -> TakeArgs {
        TakeArgs {
            agents: agents
                .iter()
                .map(|a| parse_agent(a).expect("an agent"))
                .collect(),
            at: at.map(str::to_string),
            json: false,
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

    pub(crate) fn take_at(&self, agents: &[&str], at: &str, now: u64) -> Result<Taken, String> {
        take_slots(
            &self.root(),
            &self.args(agents, Some(at)),
            now,
            &mut Vec::new(),
        )
    }

    /// End every lease of `taken` by removing its lock file, past the code of `release`.
    pub(crate) fn release_all(&self, taken: &Taken) {
        for s in &taken.slots {
            unlock_worktree(&s.path).expect("unlocked");
        }
    }
}

/// The arguments of a prune with an age and no option.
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

/// The pool's holder of the lease of the slot at `path`, read past the code under test.
pub(crate) fn holder(path: &Path) -> Option<Holder> {
    worktree_lock_holder(path)
        .expect("the lease")
        .and_then(|text| Holder::parse(&text))
}

/// The names of the entries of the directory at `path`, sorted.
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

pub(crate) fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("its directory");
    std::fs::write(path, text).expect("a file");
}

/// Commit, on the detached HEAD of the slot at `path`, a change to its README, as an agent would,
/// and give the commit's full object name: a commit no ref reaches.
pub(crate) fn commit_in(path: &Path, message: &str) -> String {
    write(path, "README.md", &format!("{message}\n"));
    git(path)
        .args(["commit", "-q", "-a", "-m", message])
        .output()
        .expect("a commit in the slot");
    commit_of(path, "HEAD").expect("HEAD")
}

/// Leave in the git directory of the slot at `path` the record a killed mutation run leaves,
/// holding a pre-image, and give the record's directory.
pub(crate) fn mutation_record(path: &Path) -> PathBuf {
    let record = git_path(path, crate::MUTATE_RECORD).expect("the record's path");
    write(&record, "pre-image", "the only copy\n");
    record
}
