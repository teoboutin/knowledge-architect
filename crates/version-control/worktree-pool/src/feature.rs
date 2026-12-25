//! `feature` makes a worktree on a new branch for a session. It lies beside the slots and is never
//! one. What the command adds to `git worktree add` is
//! `design@worktree-pool@feature-worktree-verb`.
//!
//! A run that fails must leave neither a worktree nor a branch, since the next run with the same
//! name would then be refused. Once Git has made them, end every failure with [`undo`]. The
//! exception is a checkout that a hook has changed. It stays, so that nobody loses what is in it.

use crate::output::{exit_on, try_write};
use crate::pool::Pool;
use crate::target_rule::{require_target_ignored, target_refusal};
use knowledge_architect_git::{
    add_branch_worktree, commit_of, delete_ref, ignores, is_branch_name, list_refs, ObjectId,
};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The arguments of [`feature`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureArgs {
    /// The name of the new branch.
    pub branch: String,
    /// The commit that the branch starts at. `None` means the HEAD of the worktree that `root` lies
    /// in.
    pub at: Option<String>,
}

/// A feature worktree that was just made, and the commit its branch starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Made {
    pub(crate) path: PathBuf,
    pub(crate) commit: String,
}

/// Make a worktree on the new branch `args.branch` and print two lines. The first is its absolute
/// path and nothing else, for a session to change into. The second is `branch <branch> at commit
/// <id>`.
///
/// Returns exit 0. If stdout cannot be written, the caller never learns the path. The worktree and
/// the branch are then removed, stderr says what is left, and the process ends with exit 2.
///
/// # Errors
///
/// Nothing was written, except perhaps the empty directory `features/`, if:
///
/// - `args.branch` is not a valid branch name, or is `@`, for which Git cannot make a worktree
/// - the branch or the worktree's directory exists
/// - `args.at`, or HEAD, names no commit
/// - `root` lies in no repository, or `GIT_INDEX_FILE` is set
/// - neither the project's ignore files in `root` nor the clone's `.git/info/exclude` ignore
///   `target/`, since Git would later refuse to remove a worktree that holds a build
/// - the `.gitignore` of the principal checkout has no rule for the pool, or a file in the pool is
///   tracked or a directory of it is a link
///
/// The error says what became of the worktree and the branch if:
///
/// - Git or a `post-checkout` hook fails, and both are removed unless the hook left an edit, an
///   untracked file or a commit
/// - the new worktree does not ignore `target/`, since its commit has no such rule, and both are
///   removed
/// - a hook changed the files, the commit or the branch, and both stay so that you can look at them
pub fn feature(root: &Path, args: &FeatureArgs) -> Result<ExitCode, String> {
    let made = feature_worktree(root, args)?;
    if let Err(e) = try_write(format_args!("{}\n", made_text(&made, &args.branch))) {
        // If stderr cannot be written either, there is nobody left to tell.
        let left = undo(root, &made, &args.branch);
        let _ = writeln!(io::stderr(), "{left}");
        exit_on(&e);
    }
    Ok(ExitCode::SUCCESS)
}

/// Remove the worktree and the branch that this run made, and say what was removed or why not. The
/// branch goes only while it is at the commit where we made it, and not at all if the worktree
/// stays.
fn undo(root: &Path, made: &Made, branch: &str) -> String {
    if let Err(e) = crate::unrecorded::rollback_worktree(
        root,
        &made.path,
        &made.commit,
        Some(&format!("refs/heads/{branch}")),
    ) {
        return format!(
            "The feature worktree {} and its branch could not be removed: {e}",
            made.path.display()
        );
    }
    let deleted = ObjectId::from_hex(&made.commit)
        .ok_or_else(|| io::Error::other(format!("`{}` is no object name", made.commit)))
        .and_then(|old| delete_ref(root, &format!("refs/heads/{branch}"), &old));
    match deleted {
        Ok(()) => "The feature worktree and its branch were removed.".to_string(),
        Err(e) => format!("The feature worktree was removed; its branch `{branch}` was not: {e}"),
    }
}

/// What [`feature`] prints, without the last line break. Callers take the whole first line as the
/// path.
pub(crate) fn made_text(made: &Made, branch: &str) -> String {
    format!(
        "{}\nbranch {branch} at commit {}",
        made.path.display(),
        made.commit
    )
}

/// The name of a branch's directory in `features/`, with `+` for each `/`, since a nested directory
/// would stay behind empty. `a/b` and `a+b` give the same name. The second is refused only while
/// the directory of the first exists, per
/// `issue@worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed`.
pub(crate) fn dir_name(branch: &str) -> String {
    branch.replace('/', "+")
}

/// Where the feature worktree of `branch` is, was or would be. It need not exist. `None` if
/// `branch` is no valid branch name, or is `@`, since no feature worktree can have such a name.
///
/// # Errors
///
/// Git cannot answer, or a directory of the pool is a link. This is no `None`, so that a search by
/// path does not leave out sessions without saying so.
pub fn feature_path(root: &Path, branch: &str) -> Result<Option<PathBuf>, String> {
    let valid = is_branch_name(root, branch)
        .map_err(|e| format!("cannot ask git whether `{branch}` is a branch name: {e}"))?;
    if !valid || dir_name(branch) == "@" {
        return Ok(None);
    }
    Ok(Some(Pool::open(root)?.features().join(dir_name(branch))))
}

/// The work of [`feature`], which prints the result.
pub(crate) fn feature_worktree(root: &Path, args: &FeatureArgs) -> Result<Made, String> {
    // Nothing is written until `create_dir_all`. Check the branch's name before you make a path of
    // it. Git refuses `..` and a name with a component that begins with `.`, so what it accepts
    // stays inside `features/`.
    let branch = args.branch.as_str();
    if std::env::var_os("GIT_INDEX_FILE").is_some() {
        return Err(
            "GIT_INDEX_FILE is set, so the new worktree's checkout would run against an index no \
             commit records: run `feature` without the variable. Nothing was written."
                .to_string(),
        );
    }
    let valid = is_branch_name(root, branch)
        .map_err(|e| format!("cannot ask git whether `{branch}` is a branch name: {e}"))?;
    if !valid {
        return Err(format!(
            "`{branch}` is no valid branch name, as `git check-ref-format --branch` reads one. \
             Nothing was written."
        ));
    }
    // For `@` Git makes the branch and then fails to add the worktree, per
    // `grounding@version-control@what-a-new-worktree-copies`. `a/@` is no problem, since its
    // directory is `a+@`.
    if dir_name(branch) == "@" {
        return Err(
            "the branch `@` would put the worktree in a directory named `@`, where git fails after \
             it makes the branch: name the branch otherwise. Nothing was written."
                .to_string(),
        );
    }
    // Asked again in the new worktree below, since its commit can have other rules.
    let prefix = require_target_ignored(root, WORKTREE_REMOVE_WOULD_REFUSE)?;
    let revision = args.at.as_deref().unwrap_or("HEAD");
    let commit = commit_of(root, revision)
        .map_err(|e| format!("cannot resolve `{revision}` to a commit: {e}"))?;
    // `full_ref_name` would fail for a branch that does not exist. `list_refs` gives `a/b` for the
    // prefix `a` too, so compare the name.
    let full = format!("refs/heads/{branch}");
    let existing = list_refs(root, &full)
        .map_err(|e| format!("cannot ask git whether the branch `{branch}` exists: {e}"))?;
    if existing.iter().any(|r| r.name == full) {
        return Err(format!(
            "the branch `{branch}` already exists: a feature worktree starts a new branch. \
             Nothing was written."
        ));
    }
    let pool = Pool::open(root)?;
    pool.require_allocation()?;
    let features = pool.features();
    let path = features.join(dir_name(branch));
    // `create_dir` lets only one of two runs have the path. Git alone would let both, since it
    // accepts an existing empty directory.
    std::fs::create_dir_all(&features)
        .map_err(|e| format!("cannot create {}: {e}", features.display()))?;
    match std::fs::create_dir(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(format!(
                "{} already exists. It belongs to another feature worktree, whose branch can \
                 differ from `{branch}` by `/` and `+` alone, or someone made it. Nothing was \
                 written.",
                path.display()
            ));
        }
        Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
    }
    if let Err(e) = add_branch_worktree(root, &path, branch, &commit) {
        // A failing `post-checkout` hook leaves the worktree and the branch. A worktree has a
        // `.git` file.
        if path.join(".git").exists() {
            let left = undo(
                root,
                &Made {
                    path,
                    commit: commit.clone(),
                },
                branch,
            );
            return Err(format!(
                "git failed after it made the feature worktree of `{branch}`: {e}. {left}"
            ));
        }
        // Git refused before it made a worktree. If the empty directory stays, it blocks the next
        // run with this name, so say so.
        let left = match std::fs::remove_dir(&path) {
            Ok(()) => "The directory made for it was removed.".to_string(),
            Err(r) if r.kind() == io::ErrorKind::NotFound => {
                "git removed the directory made for it.".to_string()
            }
            Err(r) => format!(
                "The directory made for it, {}, could not be removed: {r}",
                path.display()
            ),
        };
        return Err(format!(
            "git refused the feature worktree of `{branch}`: {e}. {left}"
        ));
    }
    let made = Made { path, commit };
    crate::unrecorded::check_checkout(&made.path, &made.commit, Some(&full))
        .map_err(|e| format!("Feature checkout retained for investigation: {e}"))?;
    // `root` ignores `target/`, and the new worktree may not. `--at` can name an older commit, and
    // the rule can be an uncommitted one.
    match ignores(&made.path, &format!("{prefix}target/")) {
        Ok(true) => Ok(made),
        Ok(false) => {
            let left = undo(root, &made, branch);
            Err(target_refusal(
                &format!("in the new worktree, at commit {},", made.commit),
                &prefix,
                WORKTREE_REMOVE_WOULD_REFUSE,
                &left,
            ))
        }
        Err(e) => {
            let left = undo(root, &made, branch);
            Err(format!(
                "cannot ask git whether `target/` is ignored in {}: {e}. {left}",
                made.path.display()
            ))
        }
    }
}

const WORKTREE_REMOVE_WOULD_REFUSE: &str =
    "`git worktree remove` would refuse the feature worktree once it holds a build";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::listing;
    use crate::prune::prune_pool;
    use crate::test_support::{Repo, BOTH_RULES, NOW};
    use knowledge_architect_git::git;

    const DAY: u64 = 86_400;

    fn args(branch: &str, at: Option<&str>) -> FeatureArgs {
        FeatureArgs {
            branch: branch.to_string(),
            at: at.map(str::to_string),
        }
    }

    /// The branch that HEAD of `path` is on, asked without the code under test.
    fn branch_of(path: &Path) -> String {
        let out = git(path)
            .args(["symbolic-ref", "HEAD"])
            .output()
            .expect("HEAD on a branch");
        String::from_utf8_lossy(&out).trim().to_string()
    }

    fn branch_exists(repo: &Repo, branch: &str) -> bool {
        let full = format!("refs/heads/{branch}");
        list_refs(&repo.root(), &full)
            .expect("the refs")
            .iter()
            .any(|r| r.name == full)
    }

    /// `transcript` searches the sessions that worked at this path. Without the check of the name,
    /// `..` would give the directory of the whole pool, and the empty name all feature worktrees.
    #[test]
    fn feature_path_is_the_feature_worktree_s_and_none_for_a_name_feature_refuses() {
        let repo = Repo::new("feature-path");
        let path = feature_path(&repo.root(), "feat/x").expect("an answer");
        let path = path.expect("a path");
        assert_eq!(path, repo.working_dir().join("features").join("feat+x"));
        for name in ["..", "", "@"] {
            assert_eq!(feature_path(&repo.root(), name), Ok(None), "{name:?}");
        }
    }

    /// A session takes the first line as the path to change into.
    #[test]
    fn a_feature_worktree_is_made_on_a_new_branch_under_features_and_its_path_printed() {
        let repo = Repo::new("feature-made");
        let first = repo.head();
        let second = repo.commit_files(&[("b.md", "# B\n")], "the second commit");
        let made = feature_worktree(&repo.root(), &args("feat/x", None)).expect("made");
        assert_eq!(
            made.path,
            repo.working_dir().join("features").join("feat+x")
        );
        assert!(made.path.is_absolute());
        assert_eq!(made.commit, second);
        assert_eq!(commit_of(&made.path, "HEAD").expect("its HEAD"), second);
        assert_eq!(branch_of(&made.path), "refs/heads/feat/x");
        assert_eq!(
            made_text(&made, "feat/x"),
            format!("{}\nbranch feat/x at commit {second}", made.path.display())
        );

        let at = feature_worktree(&repo.root(), &args("older", Some(&first))).expect("made");
        assert_eq!(commit_of(&at.path, "HEAD").expect("its HEAD"), first);
    }

    /// Each refusal has to come before Git makes the branch. Git accepts `@` as the name of a
    /// branch and only fails later, so it has a check of its own.
    #[test]
    fn a_refused_feature_writes_nothing() {
        let repo = Repo::new("feature-refused");
        let features = repo.working_dir().join("features");
        for bad in ["..", "a..b", "-x", "@{-1}", "a b"] {
            let why = feature_worktree(&repo.root(), &args(bad, None)).expect_err("refused");
            assert!(why.contains("no valid branch name"), "{bad}: {why}");
        }
        assert!(!features.exists(), "an invalid name wrote nothing");
        let why = feature_worktree(&repo.root(), &args("@", None)).expect_err("refused");
        assert!(why.contains("a directory named `@`"), "{why}");
        assert!(!features.exists(), "nothing was written: {why}");
        assert!(!branch_exists(&repo, "@"), "no branch `@` was made");
        git(&repo.root())
            .args(["branch", "taken"])
            .output()
            .expect("a branch");
        let why = feature_worktree(&repo.root(), &args("taken", None)).expect_err("refused");
        assert!(why.contains("already exists"), "{why}");
        assert!(!features.exists(), "nothing was written: {why}");

        feature_worktree(&repo.root(), &args("twice", None)).expect("the first run");
        let why = feature_worktree(&repo.root(), &args("twice", None)).expect_err("refused");
        assert!(why.contains("the branch `twice` already exists"), "{why}");

        let bare = Repo::with_files("feature-unignored", &[("README.md", "# R\n")]);
        let why = feature_worktree(&bare.root(), &args("x", None)).expect_err("refused");
        assert!(why.contains("`target/` is not ignored"), "{why}");
        assert!(why.contains("`git worktree remove`"), "{why}");
        assert!(!bare.pool_dir().exists(), "nothing was written");
        assert!(!bare.working_dir().exists(), "nothing was written");
        assert!(!branch_exists(&bare, "x"));
    }

    /// `root` ignores `target/` and the new worktree does not, first because `--at` names an older
    /// commit, then because the rule is not committed. The same name must work afterwards.
    #[test]
    fn a_worktree_whose_commit_ignores_no_target_is_removed_with_its_branch() {
        let repo = Repo::with_files("feature-target-at", &[("README.md", "# R\n")]);
        let bare = repo.head();
        repo.commit_files(&[(".gitignore", BOTH_RULES)], "ignore target");
        let features = repo.working_dir().join("features");
        let why = feature_worktree(&repo.root(), &args("f1", Some(&bare))).expect_err("refused");
        assert!(why.contains("in the new worktree, at commit"), "{why}");
        assert!(why.contains("its branch were removed"), "{why}");
        assert!(!features.join("f1").exists(), "the worktree was removed");
        assert!(!branch_exists(&repo, "f1"), "the branch was removed");
        feature_worktree(&repo.root(), &args("f1", None)).expect("the same name, at HEAD");

        let uncommitted = Repo::with_files("feature-target-uncommitted", &[("README.md", "# R\n")]);
        std::fs::write(uncommitted.root().join(".gitignore"), BOTH_RULES).expect("a rule");
        let why = feature_worktree(&uncommitted.root(), &args("f2", None)).expect_err("refused");
        assert!(why.contains("in the new worktree"), "{why}");
        assert!(!branch_exists(&uncommitted, "f2"), "the branch was removed");
    }

    /// A `post-checkout` hook fails, as Git LFS's does without `git-lfs`. The same name must work
    /// afterwards.
    #[cfg(unix)]
    #[test]
    fn a_failure_of_git_after_it_made_the_worktree_removes_it_with_its_branch() {
        use std::os::unix::fs::PermissionsExt as _;
        let repo = Repo::new("feature-hook-fails");
        let hooks = repo.root().join(".git").join("failing-hooks");
        std::fs::create_dir_all(&hooks).expect("a hooks directory");
        let hook = hooks.join("post-checkout");
        std::fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("a hook");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
        let set_hooks = |dir: &Path| {
            git(&repo.root())
                .args([
                    "config",
                    "core.hooksPath",
                    dir.to_str().expect("a UTF-8 path"),
                ])
                .output()
                .expect("configured")
        };
        set_hooks(&hooks);
        let path = repo.working_dir().join("features").join("f");
        let why = feature_worktree(&repo.root(), &args("f", None)).expect_err("refused");
        assert!(why.contains("git failed after it made"), "{why}");
        assert!(why.contains("its branch were removed"), "{why}");
        assert!(!path.exists(), "the worktree was removed");
        assert!(!branch_exists(&repo, "f"), "the branch was removed");
        set_hooks(&repo.root().join(".git").join("no-hooks"));
        feature_worktree(&repo.root(), &args("f", None)).expect("the same name, no hook");
    }

    /// The project's rule covers `proj/target/`. Asked about `target/` at the top of the worktree,
    /// Git would say that nothing ignores it.
    #[test]
    fn a_project_in_a_subdirectory_is_asked_under_its_prefix() {
        let repo = Repo::with_files(
            "feature-subdirectory",
            &[
                ("proj/.gitignore", "/target/\n"),
                ("proj/README.md", "# P\n"),
            ],
        );
        let made = feature_worktree(&repo.root().join("proj"), &args("f", None)).expect("made");
        assert!(made.path.join("proj").join("README.md").is_file());
    }

    /// At the older commit the project's directory is a symbolic link, and Git refuses to answer
    /// for a path beyond one.
    #[cfg(unix)]
    #[test]
    fn a_question_git_cannot_answer_in_the_new_worktree_removes_it_with_its_branch() {
        let repo = Repo::with_files("feature-symlink", &[("other/README.md", "# O\n")]);
        std::os::unix::fs::symlink("other", repo.root().join("proj")).expect("a link");
        let linked = repo.commit_files(&[], "proj is a link");
        std::fs::remove_file(repo.root().join("proj")).expect("the link removed");
        repo.commit_files(&[("proj/.gitignore", "/target/\n")], "proj is a directory");
        let why = feature_worktree(&repo.root().join("proj"), &args("f", Some(&linked)))
            .expect_err("refused");
        assert!(
            why.contains("cannot ask git whether `target/` is ignored"),
            "{why}"
        );
        assert!(why.contains("its branch were removed"), "{why}");
        assert!(!repo.working_dir().join("features").join("f").exists());
        assert!(!branch_exists(&repo, "f"), "the branch was removed");
    }

    /// Git refuses to remove a worktree with an untracked file. The branch has to stay too, since
    /// the worktree is on it.
    #[test]
    fn an_undo_whose_removal_is_refused_keeps_the_branch() {
        let repo = Repo::new("feature-undo-refused");
        let made = feature_worktree(&repo.root(), &args("f", None)).expect("made");
        std::fs::write(made.path.join("untracked.txt"), "x\n").expect("an untracked file");
        let left = undo(&repo.root(), &made, "f");
        assert!(left.contains("could not be removed"), "{left}");
        assert!(made.path.is_dir(), "the worktree stays");
        assert!(branch_exists(&repo, "f"), "the branch stays");
    }

    /// Git would accept the empty directory, and two runs could then share one.
    #[test]
    fn an_empty_directory_at_the_path_is_refused_and_no_branch_made() {
        let repo = Repo::new("feature-exclusive");
        let path = repo.working_dir().join("features").join("a+b");
        std::fs::create_dir_all(&path).expect("an empty directory");
        let why = feature_worktree(&repo.root(), &args("a/b", None)).expect_err("refused");
        assert!(why.contains("already exists"), "{why}");
        assert!(!branch_exists(&repo, "a/b"));
    }

    /// Git refuses the branch `a/b` while there is a branch `a`, which our own checks do not
    /// notice. The directory made for it has to go, or the next run is refused too.
    #[test]
    fn a_refusal_of_git_removes_the_directory_made_for_it() {
        let repo = Repo::new("feature-git-refuses");
        git(&repo.root())
            .args(["branch", "a"])
            .output()
            .expect("a branch");
        let why = feature_worktree(&repo.root(), &args("a/b", None)).expect_err("refused");
        assert!(why.contains("git refused"), "{why}");
        assert!(why.contains("was removed"), "{why}");
        assert!(!repo.working_dir().join("features").join("a+b").exists());
        assert!(!branch_exists(&repo, "a/b"));
    }

    /// A session takes a slot from inside its feature worktree. It has to come from the pool that
    /// everyone uses, and `prune` must not treat the worktree as a slot.
    #[test]
    fn the_pool_is_shared_from_a_feature_worktree_and_never_counts_one_as_a_slot() {
        let repo = Repo::new("feature-pool");
        let made = feature_worktree(&repo.root(), &args("feat", None)).expect("made");
        let taken =
            crate::take::take_slots(&made.path, &repo.args(&["a"], None), NOW, &mut Vec::new())
                .expect("a take from the feature worktree");
        let worktrees = repo.working_dir().join("slots");
        assert_eq!(
            taken.slots[0].path.canonicalize().expect("the slot"),
            worktrees.join("1").canonicalize().expect("slot 1")
        );
        repo.release_all(&taken);

        let (_, slots, _) = listing(&repo.root(), NOW).expect("a listing");
        assert_eq!(slots.iter().map(|s| s.slot).collect::<Vec<_>>(), vec![1]);
        let pruned = prune_pool(
            &repo.root(),
            &crate::test_support::unused_for(7),
            NOW + 10 * DAY,
        )
        .expect("pruned");
        assert_eq!(pruned.slots, vec![1]);
        assert!(
            made.path.join(".git").is_file(),
            "the feature worktree stays"
        );
        assert_eq!(branch_of(&made.path), "refs/heads/feat");
    }
}
