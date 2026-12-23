//! The linked worktrees of a repository: its common directory, a detached worktree added, a
//! worktree added on a new branch, detached at a commit, brought from one commit's tree to
//! another's, asked whether its tracked files differ from HEAD, cleaned of its untracked files, a path named in its git directory, locked and
//! unlocked, removed, and the records of worktrees pruned. These are the operations the worktrees
//! of the shared pool need.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`. The lock is a file this module creates, in the
//! directory git names, rather than a run of `git worktree lock`, per
//! `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`: "lock this worktree" is an operation
//! in git's terms, however many git commands it takes, zero included.
//!
//! **Every operation here refuses to run while `GIT_INDEX_FILE` is set**, before it runs
//! anything. The library keeps that variable so that a pre-commit hook judges the tree its commit
//! records, per `design@git@index-file-variable-kept`; a worktree operation belongs to no commit,
//! and under a hook the variable names another index, against which `checkout` and `clean` in a
//! worktree would run. `init` refuses it on the same argument, in `path@create@src/command.rs`.
//!
//! A path git prints is read as git's bytes, through the decoder the listings share, per
//! `design@git@a-path-is-bytes`; outside Unix that decoder decodes, per
//! `issue@git@paths-are-decoded-outside-the-listings`.

pub(crate) mod registry;
pub(crate) mod slot;

use crate::invocation::{as_path, git, Invocation};
use crate::objects::ObjectId;
use crate::repository::commit_of;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The name of the file whose presence in a linked worktree's git directory git reads as the
/// worktree's lock, the file `git worktree lock` writes its reason into.
const LOCK_FILE: &str = "locked";

/// Refuse a worktree operation while `GIT_INDEX_FILE` is set, naming the operation.
pub(crate) fn refuse_index_file(operation: &str) -> io::Result<()> {
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(io::Error::other(format!(
            "GIT_INDEX_FILE is set, so {operation} would run against an index no commit of the \
             worktree records: run it without the variable. Nothing was run."
        )));
    }
    Ok(())
}

/// The one absolute path `git rev-parse --path-format=absolute <asked...>` prints in `dir`, read as
/// git's bytes, its line ending dropped.
fn rev_parse_path(dir: &Path, asked: &[&str]) -> io::Result<PathBuf> {
    let out = git(dir)
        .args(["rev-parse", "--path-format=absolute"])
        .args(asked)
        .output()?;
    let line = out.strip_suffix(b"\n").unwrap_or(&out);
    // A carriage return before the line feed is dropped on Windows alone, where no file name holds
    // that character; on the other systems it is a byte of a name, such as one `git_path` is
    // given, and dropping it would answer another path.
    let line = if cfg!(windows) {
        line.strip_suffix(b"\r").unwrap_or(line)
    } else {
        line
    };
    if line.is_empty() {
        return Err(io::Error::other(format!(
            "`git rev-parse {}` printed no path in {}",
            asked.join(" "),
            dir.display()
        )));
    }
    Ok(as_path(line))
}

/// The common directory of the repository `dir` lies in, absolute: the `.git` directory of its
/// main worktree, in a clone whose `.git` is a directory, from the main worktree or a linked one
/// alike. Needs `git` 2.31 or newer, which reads `--path-format`.
///
/// Unlike [`crate::main_worktree_path`], which answers `None` where git cannot say, this fails
/// with git's reason, since a caller writes under the directory it answers.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `dir` lies in no repository, or `git rev-parse` fails for another reason: an `Err` carrying
///   git's reason, as [`Invocation::output`] says;
/// - git prints no path.
pub fn common_dir(dir: &Path) -> io::Result<PathBuf> {
    refuse_index_file("reading the common directory")?;
    rev_parse_path(dir, &["--git-common-dir"])
}

/// Add a linked worktree at `path`, detached at `commit`, from the repository `root` lies in:
/// `git worktree add --detach`. git creates `path` and its missing parents, and refuses a `path`
/// that already exists and is not an empty directory.
///
/// `commit` and `path` follow `--`, so each is read as what it is, never as an option: a `commit`
/// that starts with `-` names no commit, and git refuses it. A bare `-` is read as `@{-1}`, the
/// commit checked out before the current one in the worktree `root` lies in, as
/// `git help worktree` says: a caller that means one commit hands a full object name it resolved,
/// such as [`crate::commit_of`] gives.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - git refuses: `root` in no repository, `path` already a worktree or a non-empty directory,
///   `commit` naming no commit; an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn add_detached_worktree(root: &Path, path: &Path, commit: &str) -> io::Result<()> {
    refuse_index_file("adding a worktree")?;
    git(root)
        .args(["worktree", "add", "--quiet", "--detach", "--"])
        .args([path.as_os_str()])
        .args([commit])
        .output()
        .map(|_| ())
}

/// Add a linked worktree at `path`, on a new branch `branch` made at `commit`, from the repository
/// `root` lies in: `git worktree add -b`. git creates `path` and its missing parents, and accepts a
/// `path` that is an existing empty directory, as a caller that creates the directory itself, so
/// that two callers never share one, relies on.
///
/// git refuses a `branch` that already exists, writing nothing. It creates the branch before it
/// adds the worktree, so a refusal of `path`, such as a non-empty directory there, leaves the new
/// branch behind, measured with git 2.53.0: a caller that must write nothing on a refusal checks
/// `path` first. `path` and `commit` follow `--`, so each is read as what it is, never as an
/// option. `branch` is checked with [`crate::is_branch_name`] before git adds anything: `git
/// worktree add -b` hands the name to a `git branch` it runs with no `--`, so a name opening with
/// `-` is read there as an option, and `-M` renamed the branch checked out to the commit's name
/// before git refused, measured with git 2.53.0. A caller that means one commit hands a full
/// object name it resolved, such as [`crate::commit_of`] gives.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `branch` is no valid branch name, `InvalidInput`, before git adds anything;
/// - git refuses: `root` in no repository, `branch` existing or in conflict with an existing ref,
///   as `a/b` is while `a` exists, `path`
///   already a worktree or a non-empty directory, `commit` naming no commit; an `Err` carrying
///   git's reason, as [`Invocation::output`] says.
pub fn add_branch_worktree(root: &Path, path: &Path, branch: &str, commit: &str) -> io::Result<()> {
    refuse_index_file("adding a worktree")?;
    if !crate::is_branch_name(root, branch)? {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("`{branch}` is no valid branch name: no worktree was added"),
        ));
    }
    git(root)
        .args(["worktree", "add", "--quiet", "-b", branch, "--"])
        .args([path.as_os_str()])
        .args([commit])
        .output()
        .map(|_| ())
}

/// Detach the worktree `worktree` lies in at `commit`: `git checkout --detach`, which updates its
/// tracked files and its index to the commit's tree and leaves its untracked files, but for one
/// whose path the commit tracks: an ignored file there is written over, and an untracked file no
/// ignore rule covers makes git refuse.
///
/// git carries over a change to a tracked file that the checkout leaves untouched, and refuses one
/// the checkout would overwrite: a caller that wants the commit's tree exactly asks
/// [`tracked_differs_from_head`] first. `commit` is resolved to its full object name first, as
/// [`commit_of`] does, and git is given that name, which opens with no `-`, so it is read as a
/// revision, never as an option. git 2.40.0 and 2.43.0 refuse `--end-of-options` after `--detach`,
/// "--detach does not take a path argument", and accept the bare object name, measured on both.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - git refuses: `commit` naming no commit, a local change the checkout would overwrite; an `Err`
///   carrying git's reason, as [`Invocation::output`] says.
pub fn detach_at(worktree: &Path, commit: &str) -> io::Result<()> {
    refuse_index_file("detaching a worktree")?;
    let commit = commit_of(worktree, commit)?;
    git(worktree)
        .args(["checkout", "--quiet", "--detach", &commit])
        .output()
        .map(|_| ())
}

/// Bring the index and the working tree of the repository `root` lies in from the tree of `old` to
/// the tree of `new`, as `git read-tree -u -m <old> <new>` does, once its caller has moved the
/// branch from `old` to `new`: a file that differs between the two trees is written or deleted, and
/// every other file is left as it is. git refuses, changing nothing, where a tracked file it would
/// write differs from `old`'s in the index or in the working tree; an untracked file that an
/// ignore rule covers, at a path `new` tracks, git overwrites, as `git checkout` and `git rebase`
/// do, since git holds an ignored file expendable. A caller that must keep such a file asks
/// [`untracked_entries`](crate::untracked_entries) first.
///
/// The index is refreshed first. `read-tree` compares a file's recorded time and size without
/// reading the file, so it would refuse one that a tool wrote again with the same bytes, per
/// `grounding@version-control@stale-index-entries`.
///
/// **It refuses while `GIT_INDEX_FILE` is set, before it runs anything**: `read-tree` writes the
/// index that variable names, which every invocation keeps, per
/// `design@git@index-file-variable-kept`, so it would bring another index to `new` while the
/// repository's own stays at `old`.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git update-index` fails, or `git read-tree` refuses or fails: an `Err` carrying git's reason, as [`Invocation::output`]
///   says.
pub fn update_worktree(root: &Path, old: &ObjectId, new: &ObjectId) -> io::Result<()> {
    refuse_index_file("bringing the working tree to a new commit")?;
    // `-q` goes on where a file really differs, which `read-tree` then judges.
    git(root)
        .args(["update-index", "-q", "--refresh"])
        .output()?;
    update_worktree_invocation(root, old, new)
        .output()
        .map(|_| ())
}

/// The invocation [`update_worktree`] runs, built unrun so a test reads its arguments, per
/// `design@git@writes-turn-automatic-gc-off`.
fn update_worktree_invocation(root: &Path, old: &ObjectId, new: &ObjectId) -> Invocation {
    git(root)
        .args(["-c", "gc.auto=0", "read-tree", "-u", "-m"])
        .args([old.as_str(), new.as_str()])
}

/// Whether the tracked files of the worktree `worktree` lies in differ from its HEAD, in its work
/// tree or in its index, over the whole worktree, submodules included: a submodule whose checked-out
/// commit or tracked files differ counts, whatever the repository's configuration says of ignoring
/// submodules. An untracked file, ignored or not, is no difference, inside a submodule too, as
/// [`clean_untracked`] leaves such a file where it is.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git status` fails: an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn tracked_differs_from_head(worktree: &Path) -> io::Result<bool> {
    refuse_index_file("asking whether tracked files differ from HEAD")?;
    let out = git(worktree)
        .args([
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=no",
            // Given on the command line, it overrides `diff.ignoreSubmodules` and a
            // `submodule.<name>.ignore` of the configuration or of `.gitmodules`; `untracked`
            // rather than `none`, so an untracked file inside a submodule, which the clean does
            // not reach, does not read as a difference after every clean.
            "--ignore-submodules=untracked",
        ])
        .output()?;
    Ok(!out.is_empty())
}

/// A commit the HEAD of the worktree `worktree` lies in reaches that neither `since` nor any ref of
/// the repository reaches, or `None` where there is none, asked with
/// `git rev-list -n 1 HEAD ^<since> --not --glob=refs/*`, without `^<since>` where `since` is
/// `None`. A ref is any ref under `refs/`, a branch, a tag, a remote-tracking branch or a stash
/// among them. The HEAD of a worktree, this one's or another's, is no ref here, nor is a reflog,
/// so a commit made on a detached HEAD past `since` and held by no ref is given: a checkout that
/// moves that HEAD leaves the commit to the worktree's reflog alone, and the removal of the
/// worktree drops that reflog, after which `git gc` can delete it. `since` itself and its
/// ancestors are never given, whether a ref reaches them or not, so a worktree detached at `since`
/// and holding nothing more answers `None` even where every ref that reached `since` has been
/// rewritten.
///
/// `since` is a revision git resolves, such as a commit's full object name.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git rev-list` fails, as for a worktree with no commit or a `since` that names no commit of
///   the repository: an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn unreached_commit_since(worktree: &Path, since: Option<&str>) -> io::Result<Option<String>> {
    refuse_index_file("asking for a commit of HEAD that no ref reaches")?;
    // `^` before the revision, so a `since` that begins with `-` is never read as an option.
    let since = since.map(|since| format!("^{since}"));
    let out = git(worktree)
        .args(["rev-list", "-n", "1", "HEAD"])
        .args(since.as_deref())
        // `--glob=refs/*` rather than `--all`: `--all` adds the HEAD of every worktree, this
        // one's included, so `--not --all` excludes HEAD itself and the answer is always `None`.
        // The glob matches across `/`, so a ref nested at any depth under `refs/` counts.
        .args(["--not", "--glob=refs/*"])
        .output()?;
    Ok(String::from_utf8_lossy(&out)
        .lines()
        .next()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string))
}

/// Delete the untracked files and directories of the worktree `worktree` lies in that no ignore
/// rule covers, over the whole worktree: `git clean -fd`. Every ignored file stays. The caller's
/// environment does not change what the clean reaches: a variable that changes how git reads a
/// pathspec, such as `GIT_LITERAL_PATHSPECS`, is removed for it.
///
/// The ignore rules are the worktree's ignore files and the clone's `.git/info/exclude`: the
/// per-user ignore file is pinned away, as for every invocation of the library, so a directory that
/// only that file ignores is deleted. A nested repository stays, as `git clean` without a second
/// `-f` leaves it, and the clean does not reach inside a submodule: an untracked file there stays.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git clean` fails: an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn clean_untracked(worktree: &Path) -> io::Result<()> {
    refuse_index_file("cleaning a worktree")?;
    let mut clean = git(worktree);
    // The pathspec `:/` is this function's own, and means the whole worktree only under git's
    // default pathspec magic: under `GIT_LITERAL_PATHSPECS` git reads it as a file named `:/`,
    // matches nothing, deletes nothing and exits 0, so a caller reads a slot as cleaned that was
    // not. The four variables that change how git reads a pathspec are removed here, for both
    // this invocation and the disposable slot clean, which share that pathspec. The others pass a caller's path, whose matching under
    // these variables is a question of their own, which this invocation does not settle.
    for variable in PATHSPEC_VARIABLES {
        clean = clean.env_remove(variable);
    }
    clean
        .args(["clean", "-f", "-d", "--quiet", "--", ":/"])
        .output()
        .map(|_| ())
}

/// The variables that change how git reads a pathspec, as `git help git` lists them.
const PATHSPEC_VARIABLES: [&str; 4] = [
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// The absolute path `name` has in the git directory of the worktree `worktree` lies in:
/// `git rev-parse --git-path`, which names a file of the worktree's own git directory, or of the
/// common directory for a name git shares between worktrees, such as `config`. The file need not
/// exist. Needs `git` 2.31 or newer, which reads `--path-format`.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git rev-parse` fails, `worktree` in no repository among its reasons: an `Err` carrying git's
///   reason, as [`Invocation::output`] says;
/// - git prints no path.
pub fn git_path(worktree: &Path, name: &str) -> io::Result<PathBuf> {
    refuse_index_file("naming a path in a git directory")?;
    rev_parse_path(worktree, &["--git-path", name])
}

/// The lock file of the linked worktree `worktree` lies in: `locked` in the directory
/// `git rev-parse --git-dir` names there. A main worktree has no lock git reads, so it is refused.
fn lock_file(worktree: &Path) -> io::Result<PathBuf> {
    let git_dir = rev_parse_path(worktree, &["--git-dir"])?;
    let common = rev_parse_path(worktree, &["--git-common-dir"])?;
    if git_dir == common {
        return Err(io::Error::other(format!(
            "{} lies in a main worktree, which git locks never: only a linked worktree has a lock",
            worktree.display()
        )));
    }
    Ok(git_dir.join(LOCK_FILE))
}

/// Lock the linked worktree `worktree` lies in, by an exclusive create of its `locked` file in the
/// directory `git rev-parse --git-dir` names there, holding `holder`; `false`, writing nothing,
/// where the file already exists. Needs `git` 2.31 or newer, which reads `--path-format`.
///
/// git reads the file as the worktree's lock, as `git worktree lock --reason` writes it, so
/// `git worktree remove` refuses the worktree unless `--force` is given twice, and
/// `git worktree prune` keeps its record even where its directory is gone. The create
/// is exclusive, so of two callers that lock one worktree at once exactly one gets `true`, which
/// `git worktree lock`, a check and then a write, does not ensure.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `worktree` lies in a main worktree, whose lock git does not read;
/// - git cannot name the directory, as [`Invocation::output`] says;
/// - the file cannot be created for another reason than its existence, or `holder` cannot be
///   written into it, in which case the file is removed.
pub fn lock_worktree(worktree: &Path, holder: &str) -> io::Result<bool> {
    refuse_index_file("locking a worktree")?;
    let path = lock_file(worktree)?;
    let mut file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => {
            return Err(io::Error::other(format!(
                "cannot create {}: {e}",
                path.display()
            )))
        }
    };
    if let Err(e) = file.write_all(holder.as_bytes()) {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(io::Error::other(format!(
            "cannot write {}: {e}",
            path.display()
        )));
    }
    Ok(true)
}

/// The text the lock of the linked worktree `worktree` lies in holds, the `holder` that
/// [`lock_worktree`] wrote or the reason of `git worktree lock`, decoded as UTF-8 with each
/// invalid sequence replaced; `None` where the worktree is not locked.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `worktree` lies in a main worktree, whose lock git does not read;
/// - git cannot name the directory, as [`Invocation::output`] says;
/// - the file exists and cannot be read.
pub fn worktree_lock_holder(worktree: &Path) -> io::Result<Option<String>> {
    refuse_index_file("reading a worktree's lock")?;
    let path = lock_file(worktree)?;
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io::Error::other(format!(
            "cannot read {}: {e}",
            path.display()
        ))),
    }
}

/// Unlock the linked worktree `worktree` lies in, by removing its `locked` file, whoever wrote it;
/// `false` where the worktree was not locked.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `worktree` lies in a main worktree, whose lock git does not read;
/// - git cannot name the directory, as [`Invocation::output`] says;
/// - the file exists and cannot be removed.
pub fn unlock_worktree(worktree: &Path) -> io::Result<bool> {
    refuse_index_file("unlocking a worktree")?;
    let path = lock_file(worktree)?;
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io::Error::other(format!(
            "cannot remove {}: {e}",
            path.display()
        ))),
    }
}

/// Remove the linked worktree at `path`, and git's record of it, from the repository `root` lies
/// in: `git worktree remove`, without `--force`.
///
/// git refuses a locked worktree, one whose tracked files differ from its HEAD or that holds an
/// untracked file no ignore rule covers, the per-user ignore file pinned away as for every
/// invocation, and one holding a checked-out submodule; an ignored file is deleted with the
/// worktree.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - git refuses: `path` no linked worktree of the repository, the worktree locked, holding a
///   change or an untracked file, or holding a checked-out submodule; an `Err` carrying git's
///   reason, as [`Invocation::output`] says.
pub fn remove_worktree(root: &Path, path: &Path) -> io::Result<()> {
    refuse_index_file("removing a worktree")?;
    git(root)
        .args(["worktree", "remove", "--"])
        .args([path.as_os_str()])
        .output()
        .map(|_| ())
}

/// Delete git's records of the linked worktrees of the repository `root` lies in whose directory
/// no longer exists: `git worktree prune`. A locked worktree's record stays.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs;
/// - `git worktree prune` fails: an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn prune_worktrees(root: &Path) -> io::Result<()> {
    refuse_index_file("pruning worktree records")?;
    git(root).args(["worktree", "prune"]).output().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The claim (`design@git@writes-turn-automatic-gc-off`): the invocation `update_worktree` runs turns
    /// automatic gc off. Mutation checked, in `update_worktree_invocation`: `"gc.auto=0"` made `"gc.auto=1"`; caught.
    #[test]
    fn the_worktree_update_runs_with_automatic_gc_off() {
        let a = ObjectId::from_hex("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").expect("an id");
        let b = ObjectId::from_hex("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").expect("an id");
        let args: Vec<String> = update_worktree_invocation(Path::new("."), &a, &b)
            .arguments()
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "-c",
                "gc.auto=0",
                "read-tree",
                "-u",
                "-m",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
            ]
        );
    }
    use crate::invocation::tests::{isolated_repository, scratch_repository, write};
    use crate::repository::main_worktree_path;

    /// Commit every change of `repo` with `message`, and give the commit's full object name.
    fn commit_all(repo: &Path, message: &str) -> String {
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-q", "--allow-empty", "-m", message])
            .output()
            .expect("a commit");
        commit_of(repo, "HEAD").expect("HEAD")
    }

    /// A repository with one commit holding `files`, and a slot added at that commit under
    /// `<common>/klarch/worktrees/1`; the guard, the repository and the slot.
    fn repository_with_slot(tag: &str, files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let scratch = scratch_repository(tag);
        let repo = scratch.path();
        for (rel, text) in files {
            write(repo, rel, text);
        }
        let commit = commit_all(repo, "the first commit");
        let slot = common_dir(repo)
            .expect("the common directory")
            .join("klarch")
            .join("worktrees")
            .join("1");
        add_detached_worktree(repo, &slot, &commit).expect("a slot");
        (scratch, slot)
    }

    /// The directory `git rev-parse --git-dir` names in `slot`, asked of git here rather than of
    /// the code under test.
    fn slot_git_dir(slot: &Path) -> PathBuf {
        let out = git(slot)
            .args(["rev-parse", "--path-format=absolute", "--git-dir"])
            .output()
            .expect("the slot's git directory");
        as_path(String::from_utf8_lossy(&out).trim().as_bytes())
    }

    fn canonical(path: &Path) -> PathBuf {
        path.canonicalize()
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The claim: a worktree added under `<common>/klarch/worktrees/` is detached at the commit
    /// given, not at the main worktree's HEAD, and the main checkout's `git status` stays empty,
    /// since git walks no file of its common directory. The second half is git's behaviour, run on
    /// each system the gates run on. Mutation checked, in `add_detached_worktree`:
    /// `.args([commit])` removed, which detaches at HEAD; caught.
    #[test]
    fn a_detached_worktree_under_the_common_directory_leaves_the_main_status_empty() {
        let scratch = scratch_repository("worktree-add");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        let first = commit_all(repo, "the first commit");
        write(repo, "a.md", "# A, again\n");
        let second = commit_all(repo, "the second commit");
        assert_ne!(first, second);
        let slot = common_dir(repo)
            .expect("the common directory")
            .join("klarch")
            .join("worktrees")
            .join("1");
        add_detached_worktree(repo, &slot, &first).expect("a slot");
        assert_eq!(commit_of(&slot, "HEAD").expect("the slot's HEAD"), first);
        let branch = git(&slot)
            .args(["symbolic-ref", "-q", "HEAD"])
            .accept(1)
            .code()
            .expect("symbolic-ref");
        assert_eq!(branch, 1, "the slot's HEAD is detached");
        assert_eq!(
            std::fs::read_to_string(slot.join("a.md")).expect("the slot's file"),
            "# A\n"
        );
        let status = git(repo)
            .args([
                "status",
                "--porcelain",
                "--untracked-files=all",
                "--ignored",
            ])
            .output()
            .expect("status");
        assert!(status.is_empty(), "{}", String::from_utf8_lossy(&status));
    }

    /// The claim: `add_branch_worktree` adds a worktree on a new branch at the commit given, into
    /// an existing empty directory too, and refuses an existing branch with git's reason, writing
    /// no worktree. Mutation checked, in `add_branch_worktree`: `"-b", branch` made
    /// `"--detach"`, which adds a detached worktree; caught. And `"-b"` made `"-B"`, which resets an
    /// existing branch; caught.
    #[test]
    fn a_worktree_on_a_new_branch_is_added_at_the_commit_and_an_existing_branch_is_refused() {
        let scratch = scratch_repository("worktree-branch");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        let first = commit_all(repo, "the first commit");
        write(repo, "a.md", "# A, again\n");
        commit_all(repo, "the second commit");
        let features = common_dir(repo)
            .expect("the common directory")
            .join("klarch")
            .join("features");
        let path = features.join("feat+x");
        std::fs::create_dir_all(&path).expect("an empty directory");
        add_branch_worktree(repo, &path, "feat/x", &first).expect("a worktree on a branch");
        assert_eq!(commit_of(&path, "HEAD").expect("its HEAD"), first);
        let branch = git(&path)
            .args(["symbolic-ref", "HEAD"])
            .output()
            .expect("HEAD on a branch");
        assert_eq!(String::from_utf8_lossy(&branch).trim(), "refs/heads/feat/x");

        let other = features.join("other");
        let refused = add_branch_worktree(repo, &other, "feat/x", "HEAD")
            .expect_err("an existing branch is refused");
        assert!(refused.to_string().contains("already exists"), "{refused}");
        assert!(!other.exists(), "no worktree was written");
        assert_eq!(
            commit_of(repo, "feat/x").expect("the branch"),
            first,
            "the existing branch is left where it was"
        );
    }

    /// The claim: a branch name git refuses, one opening with `-` included, is refused before git
    /// runs, so no branch is renamed or made; and `path` follows `--`, so a relative path opening
    /// with `-` is a path. Mutations checked, in `add_branch_worktree`: the check
    /// `if !crate::is_branch_name(root, branch)? {` made `if false {`, which lets `-M` rename the
    /// branch checked out; caught. And `"-b", branch, "--"` made `"-b", branch`, which reads the
    /// path as an option; caught.
    #[test]
    fn a_branch_name_opening_with_a_dash_moves_no_ref_and_a_dash_path_is_a_path() {
        let scratch = scratch_repository("worktree-branch-dash");
        let repo = scratch.path();
        write(
            repo, "a.md", "# A
",
        );
        let first = commit_all(repo, "the first commit");
        let refs = |repo: &Path| {
            let out = git(repo)
                .args(["for-each-ref", "--format=%(refname)", "refs/heads"])
                .output()
                .expect("the branches");
            String::from_utf8_lossy(&out).into_owned()
        };
        let before = refs(repo);
        for name in ["-M", "-f", "--detach"] {
            let refused = add_branch_worktree(repo, &repo.join("wt"), name, &first)
                .expect_err("a dash name is refused");
            assert_eq!(
                refused.kind(),
                io::ErrorKind::InvalidInput,
                "{name}: {refused}"
            );
            assert_eq!(refs(repo), before, "{name}: no ref moved");
        }
        add_branch_worktree(repo, Path::new("-wt"), "dash", &first).expect("a path opening with -");
        assert_eq!(
            commit_of(&repo.join("-wt"), "HEAD").expect("its HEAD"),
            first
        );
    }

    /// The claim: `common_dir` answers the main worktree's `.git` from the main worktree and from a
    /// linked one, and fails with git's reason outside a repository, where `main_worktree_path`
    /// answers `None`. Mutation checked, in `common_dir`: `"--git-common-dir"` made `"--git-dir"`,
    /// which answers the slot's own git directory from the slot; caught.
    #[test]
    fn the_common_directory_is_the_main_git_directory_or_an_error_with_git_s_reason() {
        let (scratch, slot) = repository_with_slot("worktree-common", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        let main = canonical(&repo.join(".git"));
        assert_eq!(canonical(&common_dir(repo).expect("from the main")), main);
        assert_eq!(canonical(&common_dir(&slot).expect("from the slot")), main);

        let outside =
            tempfile::TempDir::with_prefix("klarch-git-nonrepo-").expect("a scratch directory");
        let e = common_dir(outside.path())
            .expect_err("no repository")
            .to_string();
        assert!(e.to_lowercase().contains("not a git repository"), "{e}");
        assert_eq!(main_worktree_path(outside.path()), None);
    }

    /// The claim: the lock is an exclusive create of `locked` in the directory
    /// `git rev-parse --git-dir` names in the slot, holding the holder's text: a second lock
    /// answers `false` and leaves the first holder's text; `git worktree remove` without
    /// `--force` refuses the locked slot; unlocking answers whether a lock was there, and the
    /// unlocked slot is removed; a main worktree, whose lock git does not read, is refused.
    /// Mutations checked, in `lock_worktree`: `.create_new(true)` made
    /// `.create(true).truncate(true)`, which answers `true` twice; caught. In `lock_file`:
    /// `git_dir.join(LOCK_FILE)` made `common.join(LOCK_FILE)`, which git reads as no lock;
    /// caught.
    #[test]
    fn a_lock_is_created_once_in_the_slot_s_git_directory_and_git_reads_it() {
        let (scratch, slot) = repository_with_slot("worktree-lock", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        assert_eq!(worktree_lock_holder(&slot).expect("no lock yet"), None);
        assert!(lock_worktree(&slot, "take 1, agent a").expect("the first lock"));
        assert!(!lock_worktree(&slot, "take 2, agent b").expect("the second lock"));

        let git_dir = slot_git_dir(&slot);
        assert_eq!(
            std::fs::read_to_string(git_dir.join("locked")).expect("the lock file"),
            "take 1, agent a"
        );
        assert_eq!(
            worktree_lock_holder(&slot).expect("the holder").as_deref(),
            Some("take 1, agent a")
        );

        let e = remove_worktree(repo, &slot)
            .expect_err("a locked worktree")
            .to_string();
        assert!(e.contains("locked"), "{e}");
        assert!(slot.is_dir());

        assert!(unlock_worktree(&slot).expect("unlocked"));
        assert!(!unlock_worktree(&slot).expect("no lock left"));
        remove_worktree(repo, &slot).expect("an unlocked worktree");
        assert!(!slot.exists());
        prune_worktrees(repo).expect("pruned");

        let e = lock_worktree(repo, "main")
            .expect_err("a main worktree")
            .to_string();
        assert!(e.contains("main worktree"), "{e}");
        assert!(!repo.join(".git").join("locked").exists());
    }

    /// The claim: the clean deletes an untracked file no ignore rule covers, over the whole
    /// worktree whatever directory of it is given, and keeps an ignored `target/`. Mutations
    /// checked, in `clean_untracked`: `"-d"` made `"-dx"`, which deletes the ignored files too;
    /// and `"--", ":/"` removed, which cleans the directory given alone; each caught.
    #[test]
    fn the_clean_keeps_an_ignored_target_and_deletes_an_untracked_file() {
        let (_scratch, slot) = repository_with_slot(
            "worktree-clean",
            &[(".gitignore", "/target/\n"), ("a.md", "# A\n")],
        );
        write(&slot, "target/debug/build.txt", "a build\n");
        write(&slot, "stray.txt", "left by an earlier lease\n");
        write(&slot, "notes/stray.md", "left too\n");
        clean_untracked(&slot.join("notes")).expect("cleaned");
        assert!(slot.join("target/debug/build.txt").is_file());
        assert!(!slot.join("stray.txt").exists());
        // git deletes no directory it runs in, so `notes/` stays, emptied.
        assert!(!slot.join("notes/stray.md").exists());
        assert!(slot.join("a.md").is_file());
    }

    /// The claim: the clean runs under the pin, so a `target/` that only a `core.excludesFile`
    /// ignores, set here in the repository's own configuration, counts as untracked and is
    /// deleted. Mutation checked, in `Invocation::run` of `path@git@src/invocation.rs`: the pin
    /// `.args(["-c", "core.excludesFile=/dev/null"])` removed, which keeps it; caught.
    #[test]
    fn the_clean_deletes_a_target_only_the_per_user_ignore_file_ignores() {
        let (scratch, slot) = repository_with_slot("worktree-pin", &[("a.md", "# A\n")]);
        let excludes = scratch.path().join(".git").join("klarch-excludes");
        std::fs::write(&excludes, "target/\n").expect("an excludes file");
        git(scratch.path())
            .args(["config", "core.excludesFile"])
            .args([excludes.as_os_str()])
            .output()
            .expect("configured");
        write(&slot, "target/debug/build.txt", "a build\n");
        clean_untracked(&slot).expect("cleaned");
        assert!(!slot.join("target").exists());
    }

    /// The claim: tracked files differ from HEAD where a tracked file is modified in the work tree
    /// or only in the index, and not for an untracked file, ignored or not. Mutation checked, in
    /// `tracked_differs_from_head`: `"--untracked-files=no"` made `"--untracked-files=all"`, which
    /// answers `true` for the untracked file; caught.
    #[test]
    fn tracked_files_differ_for_a_modified_file_and_not_for_an_untracked_one() {
        let (_scratch, slot) = repository_with_slot(
            "worktree-differs",
            &[(".gitignore", "/target/\n"), ("a.md", "# A\n")],
        );
        assert!(!tracked_differs_from_head(&slot).expect("a clean slot"));
        write(&slot, "untracked.md", "# U\n");
        write(&slot, "target/out.txt", "a build\n");
        assert!(!tracked_differs_from_head(&slot).expect("an untracked file"));
        write(&slot, "a.md", "# A, modified\n");
        assert!(tracked_differs_from_head(&slot).expect("a modified file"));
        git(&slot).args(["add", "a.md"]).output().expect("staged");
        write(&slot, "a.md", "# A\n");
        assert!(tracked_differs_from_head(&slot).expect("a change in the index alone"));
    }

    /// The claim (C11, `git`'s half): once the branch has moved from `old` to `new`,
    /// `update_worktree` brings the index and the working tree to `new`'s tree: a changed file is
    /// rewritten, an added one written, a deleted one removed, an untracked file kept, and
    /// `git status` then names no tracked path. Mutation checked: `"-u"` dropped from the
    /// arguments, which updates the index alone; caught.
    #[test]
    fn the_working_tree_is_brought_to_the_new_tip() {
        let scratch = isolated_repository("update-worktree");
        let repo = scratch.path();
        write(repo, "a.md", "old\n");
        write(repo, "gone.md", "gone\n");
        let old = crate::invocation::tests::commit_all(repo, "old");
        write(repo, "a.md", "new\n");
        write(repo, "added.md", "added\n");
        std::fs::remove_file(repo.join("gone.md")).expect("removed");
        let new = crate::invocation::tests::commit_all(repo, "new");
        git(repo)
            .args(["reset", "-q", "--hard", old.as_str()])
            .output()
            .expect("back at the old tip");
        git(repo)
            .args(["update-ref", "refs/heads/main", new.as_str(), old.as_str()])
            .output()
            .expect("the branch moved");
        write(repo, "untracked.md", "kept\n");
        update_worktree(repo, &old, &new).expect("updated");
        assert_eq!(
            std::fs::read_to_string(repo.join("a.md")).expect("a"),
            "new\n"
        );
        assert!(repo.join("added.md").is_file());
        assert!(!repo.join("gone.md").exists());
        assert!(repo.join("untracked.md").is_file());
        assert!(!tracked_differs_from_head(repo).expect("status"));
    }

    /// The claim: a submodule whose tracked file is modified differs, even where the repository's
    /// configuration sets `diff.ignoreSubmodules` to `all`, and an untracked file inside a
    /// submodule does not differ, before or after the clean, which leaves it. Mutations checked,
    /// in `tracked_differs_from_head`: `"--ignore-submodules=untracked",` removed, which honours
    /// the configuration; and made `"--ignore-submodules=none",`, which counts the untracked file;
    /// each caught.
    #[test]
    fn a_modified_submodule_differs_whatever_the_configuration_and_its_untracked_file_does_not() {
        let sub = scratch_repository("worktree-submodule-source");
        write(sub.path(), "a.md", "# A\n");
        commit_all(sub.path(), "the submodule's commit");
        let scratch = scratch_repository("worktree-submodule");
        let repo = scratch.path();
        write(repo, "r.md", "# R\n");
        git(repo)
            .args([
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                "--",
            ])
            .args([sub.path().as_os_str()])
            .args(["s"])
            .output()
            .expect("a submodule");
        let commit = commit_all(repo, "the first commit");
        let slot = common_dir(repo)
            .expect("the common directory")
            .join("klarch")
            .join("worktrees")
            .join("1");
        add_detached_worktree(repo, &slot, &commit).expect("a slot");
        git(&slot)
            .args([
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "update",
                "--init",
                "-q",
            ])
            .output()
            .expect("the submodule checked out");
        assert!(!tracked_differs_from_head(&slot).expect("a clean slot"));

        write(&slot, "s/untracked.txt", "left in the submodule\n");
        assert!(!tracked_differs_from_head(&slot).expect("an untracked file in the submodule"));
        clean_untracked(&slot).expect("cleaned");
        assert!(
            slot.join("s/untracked.txt").is_file(),
            "the clean leaves it"
        );
        assert!(!tracked_differs_from_head(&slot).expect("still no difference"));

        git(repo)
            .args(["config", "diff.ignoreSubmodules", "all"])
            .output()
            .expect("configured");
        write(&slot, "s/a.md", "# A, modified\n");
        assert!(tracked_differs_from_head(&slot).expect("a modified submodule"));
    }

    /// The claim: `git worktree remove` without `--force` refuses a worktree holding an untracked
    /// file no ignore rule covers, and leaves it and the file. Mutation checked, in
    /// `remove_worktree`: `.args(["worktree", "remove", "--"])` made
    /// `.args(["worktree", "remove", "--force", "--"])`; caught.
    #[test]
    fn a_worktree_holding_an_untracked_unignored_file_is_not_removed() {
        let (scratch, slot) =
            repository_with_slot("worktree-remove-untracked", &[("a.md", "# A\n")]);
        write(&slot, "notes.txt", "an untracked file\n");
        let e = remove_worktree(scratch.path(), &slot)
            .expect_err("an untracked file")
            .to_string();
        assert!(e.contains("untracked"), "{e}");
        assert!(slot.join("notes.txt").is_file());
    }

    /// The paths of the worktrees `git worktree list --porcelain` lists in `repo`, its records.
    fn listed_worktrees(repo: &Path) -> String {
        let out = git(repo)
            .args(["worktree", "list", "--porcelain"])
            .output()
            .expect("the worktrees");
        String::from_utf8_lossy(&out).into_owned()
    }

    /// The claim: `prune_worktrees` deletes git's record of a linked worktree whose directory is
    /// gone, and keeps the record of a locked one whose directory is gone. Mutation checked, in
    /// `prune_worktrees`: `.args(["worktree", "prune"])` made
    /// `.args(["worktree", "prune", "--dry-run"])`; caught.
    #[test]
    fn a_prune_deletes_the_record_of_a_deleted_worktree_and_keeps_a_locked_one() {
        let (scratch, slot) = repository_with_slot("worktree-prune", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        let commit = commit_of(repo, "HEAD").expect("HEAD");
        let locked = slot.with_file_name("2");
        add_detached_worktree(repo, &locked, &commit).expect("a second slot");
        assert!(lock_worktree(&locked, "a holder").expect("locked"));
        std::fs::remove_dir_all(&slot).expect("the slot deleted by hand");
        std::fs::remove_dir_all(&locked).expect("the locked slot deleted by hand");
        let before = listed_worktrees(repo);
        assert!(before.contains("worktrees/1\n"), "{before}");
        prune_worktrees(repo).expect("pruned");
        let after = listed_worktrees(repo);
        assert!(!after.contains("worktrees/1\n"), "{after}");
        assert!(after.contains("worktrees/2\n"), "{after}");
    }

    /// The claim: on a system other than Windows, `git_path` keeps a carriage return that ends the
    /// name it is given, a byte of a name there. Mutation checked, in `rev_parse_path`:
    /// `let line = if cfg!(windows) {` made `let line = if true {`; caught.
    #[cfg(not(windows))]
    #[test]
    fn a_git_path_keeps_a_carriage_return_ending_its_name() {
        let (_scratch, slot) = repository_with_slot("worktree-cr", &[("a.md", "# A\n")]);
        let path = git_path(&slot, "foo\r").expect("a git path");
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("foo\r"));
    }

    /// The claim: with no `since`, a slot detached at a commit a branch holds, its tip or an
    /// ancestor of it, holds no commit that no ref reaches, and a commit made on its detached HEAD
    /// is given; a branch made there reaches it again. Mutation checked, in
    /// `unreached_commit_since`: `"--glob=refs/*"` made `"--all"`, which counts the slot's own
    /// HEAD as a ref; caught.
    #[test]
    fn a_commit_made_on_a_detached_head_is_reached_by_no_ref() {
        let (_scratch, slot) = repository_with_slot("worktree-reached", &[("a.md", "# A\n")]);
        assert_eq!(
            unreached_commit_since(&slot, None).expect("the slot's HEAD"),
            None
        );
        write(&slot, "a.md", "# A, an agent's work\n");
        let work = commit_all(&slot, "an agent's commit");
        assert_eq!(
            unreached_commit_since(&slot, None).expect("a commit no ref holds"),
            Some(work)
        );
        git(&slot)
            .args(["branch", "kept"])
            .output()
            .expect("a branch");
        assert_eq!(
            unreached_commit_since(&slot, None).expect("a branch holds it"),
            None
        );
        write(&slot, "a.md", "# A, more work\n");
        commit_all(&slot, "a second commit");
        git(&slot)
            .args(["branch", "-f", "kept"])
            .output()
            .expect("the branch moved on");
        git(&slot)
            .args(["checkout", "-q", "--detach", "HEAD~1"])
            .output()
            .expect("detached at the commit before");
        assert_eq!(
            unreached_commit_since(&slot, None).expect("a commit the branch holds, not its tip"),
            None
        );
    }

    /// The claim: `detach_at` reads its `commit` as a revision, never as an option, so a value such
    /// as `--force`, which `git checkout --detach` would read as discarding the slot's uncommitted
    /// change, is refused and the change kept. Mutation checked: `let commit = commit_of(worktree,
    /// commit)?;` made `let commit = commit.to_string();`; caught.
    #[test]
    fn a_detach_reads_an_option_shaped_value_as_no_revision() {
        let (_scratch, slot) = repository_with_slot("worktree-option", &[("a.md", "# A\n")]);
        write(&slot, "a.md", "# A, an agent's change\n");
        assert!(detach_at(&slot, "--force").is_err(), "no such revision");
        assert_eq!(
            std::fs::read_to_string(slot.join("a.md")).expect("the file"),
            "# A, an agent's change\n"
        );
    }

    /// The claim: `since` and its ancestors are never given, so a slot detached at a commit that
    /// no ref reaches any longer, the branch that held it rewritten, holds nothing past `since`;
    /// a commit made on that HEAD is given; and a `since` that names no commit is an `Err`.
    /// Mutation checked, in `unreached_commit_since`: `.args(since.as_deref())` made
    /// `.args(None::<&str>)`, which asks past no commit; caught.
    #[test]
    fn a_commit_no_ref_reaches_is_given_only_past_since() {
        let (scratch, slot) = repository_with_slot("worktree-since", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        write(repo, "a.md", "# A, second\n");
        let taken = commit_all(repo, "the commit a take detaches at");
        detach_at(&slot, &taken).expect("detached");
        // The branch rewritten, as a reword or a rebase rewrites it: its tip is a new commit with
        // the same tree, and no ref reaches `taken` any longer.
        git(repo)
            .args(["commit", "-q", "--amend", "-m", "the commit reworded"])
            .output()
            .expect("the branch rewritten");
        assert_ne!(commit_of(repo, "HEAD").expect("the new tip"), taken);
        assert_eq!(
            unreached_commit_since(&slot, None).expect("no ref reaches the slot's HEAD"),
            Some(taken.clone())
        );
        assert_eq!(
            unreached_commit_since(&slot, Some(&taken)).expect("HEAD is `since`"),
            None
        );
        write(&slot, "a.md", "# A, an agent's work\n");
        let work = commit_all(&slot, "an agent's commit");
        assert_eq!(
            unreached_commit_since(&slot, Some(&taken)).expect("a commit past `since`"),
            Some(work)
        );
        assert!(unreached_commit_since(&slot, Some("no-such-revision")).is_err());
    }

    /// The claim: `git_path` names a path in the slot's own git directory, not in the common
    /// directory, the one `git rev-parse --git-dir` names there; and the slot detached at another
    /// commit holds that commit's tree. Mutations checked: in `git_path`, `&["--git-path", name]`
    /// made `&["--git-common-dir"]`, which names the common directory; in `detach_at`, the
    /// argument `commit` removed, which detaches at the slot's HEAD; each caught.
    #[test]
    fn a_git_path_lies_in_the_slot_s_own_git_directory() {
        let (scratch, slot) = repository_with_slot("worktree-git-path", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        let record = git_path(&slot, "knowledge-architect-mutate").expect("a git path");
        assert_eq!(
            record.file_name().and_then(|n| n.to_str()),
            Some("knowledge-architect-mutate")
        );
        let parent = canonical(record.parent().expect("a parent"));
        assert_eq!(parent, canonical(&slot_git_dir(&slot)));
        assert_ne!(parent, canonical(&repo.join(".git")));

        write(repo, "a.md", "# A, second\n");
        let second = commit_all(repo, "the second commit");
        detach_at(&slot, &second).expect("detached");
        assert_eq!(commit_of(&slot, "HEAD").expect("the slot's HEAD"), second);
        assert_eq!(
            std::fs::read_to_string(slot.join("a.md")).expect("the file"),
            "# A, second\n"
        );
    }
}
