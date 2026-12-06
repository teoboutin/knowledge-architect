//! `feature`: a feature worktree made for a session's branch, a linked worktree at
//! `<common>/klarch/features/<name>` on a new branch, beside the slots and never one of them.
//!
//! Every refusal comes before the first write, the exclusive create of the worktree's directory,
//! and writes nothing; a refusal of git after it removes that directory, still empty, so a refused
//! run leaves no directory and no branch, git refusing a branch it cannot create before it writes
//! the branch.

use crate::output::outln;
use crate::pool::Pool;
use crate::take::target_refusal;
use knowledge_architect_git::{
    add_branch_worktree, commit_of, ignores, is_branch_name, list_refs, worktree_prefix,
};
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// What `worktree feature` makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureArgs {
    /// The new branch's name, as `git check-ref-format --branch` accepts one.
    pub branch: String,
    /// The commit the branch starts at; HEAD of the worktree the command runs in where `None`.
    pub at: Option<String>,
}

/// One feature worktree made: its path and the commit its new branch starts at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Made {
    pub(crate) path: PathBuf,
    pub(crate) commit: String,
}

/// Make the feature worktree of `args.branch`, from the clone `root` lies in, and print its
/// absolute path alone on the first line, which a session enters, then
/// `branch <branch> at commit <full object name>`.
///
/// Exit 0 where it made the worktree.
///
/// # Errors
///
/// An `Err`, the command could not run, where, writing nothing:
///
/// - `args.branch` is no valid branch name, or `GIT_INDEX_FILE` is set;
/// - `target/` is not ignored in `root`, by the project's ignore files or the clone's
///   `.git/info/exclude`, since `git worktree remove` refuses a worktree holding an untracked
///   `target/`;
/// - `args.at`, or HEAD, names no commit;
/// - the branch exists, or the worktree's path exists;
/// - `root` lies in no repository, or git refuses the worktree, whose reason the error carries, and
///   the directory made for it is removed.
pub fn feature(root: &Path, args: &FeatureArgs) -> Result<ExitCode, String> {
    let made = feature_worktree(root, args)?;
    outln!("{}", made_text(&made, &args.branch));
    Ok(ExitCode::SUCCESS)
}

/// What [`feature`] prints for `made`, without the last line feed: the path alone on the first
/// line, so a caller takes the first line whole, then the branch and its commit.
pub(crate) fn made_text(made: &Made, branch: &str) -> String {
    format!(
        "{}\nbranch {branch} at commit {}",
        made.path.display(),
        made.commit
    )
}

/// The directory name of `branch` under `features/`: each `/` made `+`, so the worktree is one
/// directory, and a branch `a/b` and a branch `a` never nest. `+` is a valid character of a branch
/// name, so `a/b` and `a+b` share one directory, whose exclusive create refuses the second.
pub(crate) fn dir_name(branch: &str) -> String {
    branch.replace('/', "+")
}

/// The worktree [`feature`] makes, and its refusals, with nothing printed.
pub(crate) fn feature_worktree(root: &Path, args: &FeatureArgs) -> Result<Made, String> {
    // The refusals that write nothing. The branch name first, before any path is computed from
    // it: git refuses `..`, a component starting with `.` and every name starting with `-`, so a
    // name it accepts, its `/` made `+`, is one component under `features/`.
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
    // The exit removes the feature worktree with `git worktree remove`, which refuses one that
    // holds an untracked file: a `target/` no rule ignores would hold its build there.
    let prefix = worktree_prefix(root)
        .map_err(|e| format!("cannot ask git where {} lies: {e}", root.display()))?;
    let ignored = ignores(root, "target/")
        .map_err(|e| format!("cannot ask git whether `target/` is ignored: {e}"))?;
    if !ignored {
        return Err(target_refusal(
            &format!("in {}", root.display()),
            &prefix,
            "`git worktree remove` would refuse the feature worktree once it holds a build",
            "Nothing was written.",
        ));
    }
    let revision = args.at.as_deref().unwrap_or("HEAD");
    let commit = commit_of(root, revision)
        .map_err(|e| format!("cannot resolve `{revision}` to a commit: {e}"))?;
    // `list_refs` matches whole segments, so `refs/heads/a/b` lists that branch alone, and no
    // `refs/heads/a/bc`; asked rather than `full_ref_name`, which fails on a name that names
    // nothing, the answer here for a branch that is free.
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
    let features = pool.features();
    let path = features.join(dir_name(branch));

    // The first write: the worktree's directory, created exclusively, as `take` creates a slot's,
    // since git accepts an existing empty directory, so two runs never share one.
    std::fs::create_dir_all(&features)
        .map_err(|e| format!("cannot create {}: {e}", features.display()))?;
    match std::fs::create_dir(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(format!(
                "{} already exists: another feature worktree, or a branch whose name differs only \
                 by `/` and `+`, has it. Nothing was written.",
                path.display()
            ));
        }
        Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
    }
    if let Err(e) = add_branch_worktree(root, &path, branch, &commit) {
        // Still empty: git refused before it wrote into it. A failure to remove it is named, since
        // the directory then blocks the next run for that name.
        let left = match std::fs::remove_dir(&path) {
            Ok(()) => "The directory made for it was removed.".to_string(),
            Err(r) => format!(
                "The directory made for it, {}, could not be removed: {r}",
                path.display()
            ),
        };
        return Err(format!(
            "git refused the feature worktree of `{branch}`: {e}. {left}"
        ));
    }
    Ok(Made { path, commit })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::list::listing;
    use crate::prune::prune_pool;
    use crate::test_support::{Repo, NOW};
    use knowledge_architect_git::{common_dir, git};

    const DAY: u64 = 86_400;

    fn args(branch: &str, at: Option<&str>) -> FeatureArgs {
        FeatureArgs {
            branch: branch.to_string(),
            at: at.map(str::to_string),
        }
    }

    /// The branch HEAD of `path` is on, read past the code under test.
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

    /// The claim: `feature` makes `<common>/klarch/features/<name>`, `/` made `+`, on a new branch
    /// at HEAD of the worktree it runs in, or at `--at`, and prints its absolute path alone on the
    /// first line, then the branch and the commit. Mutation checked, in `dir_name`:
    /// `branch.replace('/', "+")` made `branch.to_string()`; caught.
    #[test]
    fn a_feature_worktree_is_made_on_a_new_branch_under_features_and_its_path_printed() {
        let repo = Repo::new("feature-made");
        let first = repo.head();
        let second = repo.commit_files(&[("b.md", "# B\n")], "the second commit");
        let made = feature_worktree(&repo.root(), &args("feat/x", None)).expect("made");
        let common = common_dir(&repo.root()).expect("the common directory");
        assert_eq!(
            made.path,
            common.join("klarch").join("features").join("feat+x")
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

    /// The claim: a branch that exists, a name git refuses as a branch's, and a `target/` no rule
    /// ignores are each refused, writing no directory and no branch; the second of two runs naming
    /// one branch is refused. Mutations checked, in `feature_worktree`: `if !valid {` made
    /// `if false {`; caught. `existing.iter().any(|r| r.name == full)` made `false`; caught.
    /// `if !ignored {` made `if false {`; caught.
    #[test]
    fn a_refused_feature_writes_nothing() {
        let repo = Repo::new("feature-refused");
        let features = repo.pool_dir().join("features");
        for bad in ["..", "a..b", "-x", "@{-1}", "a b"] {
            let why = feature_worktree(&repo.root(), &args(bad, None)).expect_err("refused");
            assert!(why.contains("no valid branch name"), "{bad}: {why}");
        }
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
        assert!(!branch_exists(&bare, "x"));
    }

    /// The claim: the worktree's directory is created exclusively, so a directory already at the
    /// path, empty, which git would accept, is refused with no branch created. Mutation checked,
    /// in `feature_worktree`: `std::fs::create_dir(&path)` made `std::fs::create_dir_all(&path)`,
    /// which accepts an existing directory; caught.
    #[test]
    fn an_empty_directory_at_the_path_is_refused_and_no_branch_made() {
        let repo = Repo::new("feature-exclusive");
        let path = repo.pool_dir().join("features").join("a+b");
        std::fs::create_dir_all(&path).expect("an empty directory");
        let why = feature_worktree(&repo.root(), &args("a/b", None)).expect_err("refused");
        assert!(why.contains("already exists"), "{why}");
        assert!(!branch_exists(&repo, "a/b"));
    }

    /// The claim: where git refuses after the directory was created, the directory is removed and
    /// git's reason returned. git refuses `a/b` while a branch `a` exists, after the checks pass,
    /// measured with git 2.53.0. Mutation checked, in `feature_worktree`: the
    /// `std::fs::remove_dir(&path)` match made `Ok::<(), io::Error>(())`; caught.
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
        assert!(!repo.pool_dir().join("features").join("a+b").exists());
        assert!(!branch_exists(&repo, "a/b"));
    }

    /// The claim: a take run in a feature worktree leases a slot of the one pool, under
    /// `<common>/klarch/worktrees/`, and `list` and `prune` neither list nor remove a feature
    /// worktree beside a free slot past its age. A regression guard of
    /// `design@worktree-pool@pool-location`, which `Pool::open` carries and this change leaves
    /// alone: no mutation of this change reaches it.
    #[test]
    fn the_pool_is_shared_from_a_feature_worktree_and_never_counts_one_as_a_slot() {
        let repo = Repo::new("feature-pool");
        let made = feature_worktree(&repo.root(), &args("feat", None)).expect("made");
        let taken = crate::take::take_slots(
            &made.path,
            &repo.args(&["a"], None),
            NOW,
            4,
            &mut Vec::new(),
        )
        .expect("a take from the feature worktree");
        let worktrees = repo.pool_dir().join("worktrees");
        assert_eq!(
            taken.slots[0].path.canonicalize().expect("the slot"),
            worktrees.join("1").canonicalize().expect("slot 1")
        );
        repo.release_all(&taken);

        let (_, slots, _) = listing(&repo.root(), NOW).expect("a listing");
        assert_eq!(slots.iter().map(|s| s.slot).collect::<Vec<_>>(), vec![1]);
        let pruned = prune_pool(&repo.root(), 7, NOW + 10 * DAY).expect("pruned");
        assert_eq!(pruned.slots, vec![1]);
        assert!(
            made.path.join(".git").is_file(),
            "the feature worktree stays"
        );
        assert_eq!(branch_of(&made.path), "refs/heads/feat");
    }
}
