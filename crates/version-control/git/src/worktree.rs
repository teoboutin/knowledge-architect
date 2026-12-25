//! Makes, updates, locks and removes linked worktrees. `design@git@slot-operations` says what
//! belongs here and what in `slot.rs`, whose functions throw away what a worktree holds.
//!
//! Every public function refuses to run while `GIT_INDEX_FILE` is set. In a pre-commit hook it
//! names the index of the commit being made, and a worktree operation would act on that one, per
//! `design@git@index-file-variable-kept`. A new function has to call `refuse_index_file` itself.
//! Add it to the list in `path@git@tests/worktree_refusal.rs` as well, since nothing else finds one
//! that forgets.

pub(crate) mod registry;
pub(crate) mod slot;

use crate::invocation::{as_path, git};
use crate::objects::ObjectId;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file that git reads as the lock of a linked worktree, in that worktree's own git directory.
const LOCK_FILE: &str = "locked";

/// Refuse to go on while `GIT_INDEX_FILE` is set. `operation` is a phrase for the error, such as
/// "adding a worktree".
pub(crate) fn refuse_index_file(operation: &str) -> io::Result<()> {
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(io::Error::other(format!(
            "GIT_INDEX_FILE is set, so {operation} would run against an index no commit of the \
             worktree records: run it without the variable. Nothing was run."
        )));
    }
    Ok(())
}

/// The absolute path that `git rev-parse` prints in `dir` for `asked`.
fn rev_parse_path(dir: &Path, asked: &[&str]) -> io::Result<PathBuf> {
    let out = git(dir)
        .args(["rev-parse", "--path-format=absolute"])
        .args(asked)
        .output()?;
    printed_path(out.strip_suffix(b"\n").unwrap_or(&out)).ok_or_else(|| {
        io::Error::other(format!(
            "`git rev-parse {}` printed no path in {}",
            asked.join(" "),
            dir.display()
        ))
    })
}

/// The absolute paths that `git rev-parse` prints in `dir` for two options, from one start of git,
/// which costs much more on Windows than elsewhere.
fn rev_parse_two(dir: &Path, first: &str, second: &str) -> io::Result<(PathBuf, PathBuf)> {
    let out = git(dir)
        .args(["rev-parse", "--path-format=absolute", first, second])
        .output()?;
    if let [one, two, b""] = out.split(|b| *b == b'\n').collect::<Vec<_>>()[..] {
        if let (Some(one), Some(two)) = (printed_path(one), printed_path(two)) {
            return Ok((one, two));
        }
    }
    // A name can hold a line break. Then only an answer of its own shows where each path ends.
    Ok((
        rev_parse_path(dir, &[first])?,
        rev_parse_path(dir, &[second])?,
    ))
}

/// The path in a line of `git rev-parse`, or `None` for an empty line.
fn printed_path(line: &[u8]) -> Option<PathBuf> {
    // No Windows name holds a carriage return. Elsewhere one can end a name, such as one given to
    // `git_path`.
    let line = if cfg!(windows) {
        line.strip_suffix(b"\r").unwrap_or(line)
    } else {
        line
    };
    (!line.is_empty()).then(|| as_path(line))
}

/// The git directory that all worktrees of a repository share, as an absolute path. In an ordinary
/// clone it is the `.git` of the main worktree.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason, as where `dir` lies in no repository.
pub fn common_dir(dir: &Path) -> io::Result<PathBuf> {
    refuse_index_file("reading the common directory")?;
    rev_parse_path(dir, &["--git-common-dir"])
}

/// Add a linked worktree at `path`, with a detached HEAD at `commit`. Git creates the directories
/// above it, and refuses a `path` that exists, unless it is an empty directory. A worktree that was
/// deleted by hand can be made again at its path, unless it is locked.
///
/// Give `commit` as a full id, such as [`crate::commit_of`] returns. Git reads a `-` as the commit
/// that was checked out before the current one.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails or refuses, with its reason.
pub fn add_detached_worktree(root: &Path, path: &Path, commit: &str) -> io::Result<()> {
    refuse_index_file("adding a worktree")?;
    // `--force` accepts a path whose worktree was deleted by hand. `git worktree prune` would allow
    // it too, and would forget every other worktree that is away, per
    // `grounding@version-control@worktree-records`.
    git(root)
        .args(["worktree", "add", "--quiet", "--force", "--detach", "--"])
        .args([path.as_os_str()])
        .args([commit])
        .output()
        .map(|_| ())
}

/// Add a linked worktree at `path`, on a new branch `branch` that starts at `commit`. Git creates
/// the directories above it and accepts an empty directory there. A caller can create that
/// directory first, so that no other caller takes the same path.
///
/// **Check `path` first.** Git makes the branch before it looks at the path, and leaves the branch
/// behind when it refuses the path, per `grounding@version-control@what-a-new-worktree-copies`.
///
/// Give `commit` as a full id, such as [`crate::commit_of`] returns.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - `branch` is no valid branch name, as `InvalidInput`. Nothing was made.
/// - Git fails or refuses, with its reason. It refuses a branch that exists, or that clashes with
///   one as `a/b` does with `a`.
pub fn add_branch_worktree(root: &Path, path: &Path, branch: &str, commit: &str) -> io::Result<()> {
    refuse_index_file("adding a worktree")?;
    // `git worktree add -b` hands the name on to `git branch`, which takes `-M` for an option and
    // renames the current branch. The grounding cited above describes it.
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

/// Bring the index and the files of a worktree from the commit `old` to `new`, after the branch has
/// moved. Only files that differ between the two are written or deleted.
/// `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves` explains the commands.
///
/// If someone has edited one of those files, or an untracked file is in the way, git refuses and
/// changes no file. **An ignored file that is in the way is overwritten.** Ask
/// [`crate::untracked_entries`] first if it has to be kept.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails or refuses, with its reason.
pub fn update_worktree(root: &Path, old: &ObjectId, new: &ObjectId) -> io::Result<()> {
    refuse_index_file("bringing the working tree to a new commit")?;
    // Without this, `read-tree` refuses a file that a tool wrote again with the same bytes, per
    // `grounding@version-control@stale-index-entries`. `-q` goes on where a file really differs,
    // which `read-tree` then judges.
    git(root)
        .args(["update-index", "-q", "--refresh"])
        .output()?;
    git(root)
        .args(["read-tree", "-u", "-m"])
        .args([old.as_str(), new.as_str()])
        .output()
        .map(|_| ())
}

/// Whether a tracked file differs from HEAD, on disk or in the index, anywhere in the worktree. A
/// submodule counts if its commit or its tracked files differ, whatever the configuration says. An
/// untracked file does not count, in a submodule either.
///
/// Git does not report an edit to a file marked `assume-unchanged` or `skip-worktree`. Ask
/// [`crate::hidden_files`] for those. Git may refresh the index while it answers.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason.
pub fn tracked_differs_from_head(worktree: &Path) -> io::Result<bool> {
    refuse_index_file("asking whether tracked files differ from HEAD")?;
    let out = git(worktree)
        .args([
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=no",
            // This overrides `diff.ignoreSubmodules` and `.gitmodules`. `none` would also count an
            // untracked file in a submodule.
            "--ignore-submodules=untracked",
        ])
        .output()?;
    Ok(!out.is_empty())
}

/// The absolute path of the file `name` in the git directory of this worktree. A name that git
/// shares between worktrees, such as `config`, gives the path in the common directory. The file
/// need not exist.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason.
pub fn git_path(worktree: &Path, name: &str) -> io::Result<PathBuf> {
    refuse_index_file("naming a path in a git directory")?;
    rev_parse_path(worktree, &["--git-path", name])
}

/// The lock file of a linked worktree. Git reads none for a main worktree, so that is an error.
fn lock_file(worktree: &Path) -> io::Result<PathBuf> {
    let (git_dir, common) = rev_parse_two(worktree, "--git-dir", "--git-common-dir")?;
    if git_dir == common {
        return Err(io::Error::other(format!(
            "{} lies in a main worktree, which git locks never: only a linked worktree has a lock",
            worktree.display()
        )));
    }
    Ok(git_dir.join(LOCK_FILE))
}

/// Lock the linked worktree that `worktree` lies in, and write `holder` into the lock. `false` if
/// it is locked already, and nothing changes then.
///
/// Of two callers at the same time, exactly one gets `true`. `git worktree lock` does not promise
/// that, per `grounding@version-control@worktree-lock`. Git respects the lock, so it neither
/// removes the worktree, unless forced twice, nor prunes its record.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - `worktree` lies in a main worktree, which has no lock.
/// - Git fails, with its reason.
/// - The lock cannot be created, or `holder` cannot be written. The lock is removed again in the
///   second case.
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

/// What the lock of a linked worktree says, which is the `holder` given to [`lock_worktree`] or the
/// reason given to `git worktree lock`. Bytes that are not UTF-8 are replaced. `None` without a
/// lock.
///
/// The text can be empty while another process is still writing it.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - `worktree` lies in a main worktree, which has no lock.
/// - Git fails, with its reason.
/// - The lock cannot be read.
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

/// Unlock a linked worktree, whoever locked it. `false` if it had no lock.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - `worktree` lies in a main worktree, which has no lock.
/// - Git fails, with its reason.
/// - The lock cannot be removed.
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

/// Remove the linked worktree at `path`, and git's record of it. Git refuses if it is locked, holds
/// a change or an untracked file that is not ignored, or has a submodule checked out.
///
/// **Git deletes ignored files without a word, and edits to files marked `assume-unchanged` or
/// `skip-worktree` too**, per `grounding@version-control@what-git-overwrites-silently`. Ask
/// [`crate::untracked_entries`] and [`crate::hidden_files`] first.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails or refuses, with its reason.
pub fn remove_worktree(root: &Path, path: &Path) -> io::Result<()> {
    refuse_index_file("removing a worktree")?;
    git(root)
        // Git looks for untracked files with its own `status`, which a user's configuration can
        // silence.
        .args(["-c", "status.showUntrackedFiles=normal"])
        .args(["worktree", "remove", "--"])
        .args([path.as_os_str()])
        .output()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{isolated_repository, scratch_repository, write};
    use crate::repository::commit_of;

    fn commit_all(repo: &Path, message: &str) -> String {
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-q", "--allow-empty", "-m", message])
            .output()
            .expect("a commit");
        commit_of(repo, "HEAD").expect("HEAD")
    }

    /// A repository with one commit that holds `files`, and a linked worktree at that commit. Keep
    /// the first value, since dropping it deletes both.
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

    /// Asked of git here, and not of the code under test.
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

    /// Git must not report the files of a worktree below its own `.git` as untracked in the main
    /// one. The commit given is not HEAD, so that a worktree made at HEAD would show.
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

    /// With `-B` in place of `-b`, an existing branch would be moved and its commits lost from it.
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

    /// Git 2.53.0 took `-M` for an option and renamed the current branch before the command failed.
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

    /// Asked from the slot, `--git-dir` would give the slot's own directory.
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
    }

    /// A second taker must not get `true`, nor replace the text of the first. Git has to see the
    /// lock too, so it has to lie in the worktree's own git directory and not in the common one.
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

        let e = lock_worktree(repo, "main")
            .expect_err("a main worktree")
            .to_string();
        assert!(e.contains("main worktree"), "{e}");
        assert!(!repo.join(".git").join("locked").exists());
    }
    /// A change that was staged and then undone on disk counts too.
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

    /// An untracked file has to survive.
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

    /// A user's setting must not hide an edit in a submodule. A build that leaves files there is no
    /// edit.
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
        git(repo)
            .args(["config", "diff.ignoreSubmodules", "all"])
            .output()
            .expect("configured");
        write(&slot, "s/a.md", "# A, modified\n");
        assert!(tracked_differs_from_head(&slot).expect("a modified submodule"));
    }

    /// An untracked file that no ignore rule covers may be somebody's only copy. Some people set
    /// `status.showUntrackedFiles` to `no`, and Git alone would then delete the file unseen.
    #[test]
    fn a_worktree_holding_an_untracked_unignored_file_is_not_removed() {
        let (scratch, slot) =
            repository_with_slot("worktree-remove-untracked", &[("a.md", "# A\n")]);
        git(scratch.path())
            .args(["config", "status.showUntrackedFiles", "no"])
            .output()
            .expect("configured");
        write(&slot, "notes.txt", "an untracked file\n");
        let e = remove_worktree(scratch.path(), &slot)
            .expect_err("an untracked file")
            .to_string();
        assert!(e.contains("untracked"), "{e}");
        assert!(slot.join("notes.txt").is_file());
    }

    /// What `git worktree list` prints in `repo`.
    fn listed_worktrees(repo: &Path) -> String {
        let out = git(repo)
            .args(["worktree", "list", "--porcelain"])
            .output()
            .expect("the worktrees");
        String::from_utf8_lossy(&out).into_owned()
    }

    /// A worktree that is only away for the moment must keep git's record.
    #[test]
    fn a_deleted_worktree_is_added_again_and_an_absent_one_is_not_forgotten() {
        let (scratch, slot) = repository_with_slot("worktree-again", &[("a.md", "# A\n")]);
        let repo = scratch.path();
        let commit = commit_of(repo, "HEAD").expect("HEAD");
        let away = slot.with_file_name("2");
        add_detached_worktree(repo, &away, &commit).expect("a second slot");
        std::fs::remove_dir_all(&slot).expect("deleted by hand");
        std::fs::rename(&away, slot.with_file_name("moved")).expect("moved away");
        add_detached_worktree(repo, &slot, &commit).expect("made again");
        assert!(slot.join("a.md").is_file());
        let listed = listed_worktrees(repo);
        assert!(listed.contains("worktrees/2\n"), "{listed}");
    }

    /// The carriage return belongs to the name, and must not be dropped with the end of the line.
    #[cfg(not(windows))]
    #[test]
    fn a_git_path_keeps_a_carriage_return_ending_its_name() {
        let (_scratch, slot) = repository_with_slot("worktree-cr", &[("a.md", "# A\n")]);
        let path = git_path(&slot, "foo\r").expect("a git path");
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("foo\r"));
    }
    /// In the common directory, all worktrees would share the file.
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
    }
}
