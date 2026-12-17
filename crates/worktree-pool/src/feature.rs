//! `feature`: a feature worktree made for a session's branch, a linked worktree at
//! `.knowledge-architect/worktrees/features/<name>` on a new branch, beside the slots and never one of them.
//!
//! Every refusal of the arguments comes before the first write to the worktree's place, the
//! reservation of its name followed by exclusive creation of its directory; a refusal of git after it removes that directory, still empty.
//! A run that fails once git has made the worktree, git failing after the checkout, its `target/`
//! not ignored at the commit or its output not written, removes the worktree, and the branch while
//! it still points at the commit it was made at, so a failed run leaves neither, but where a
//! removal fails, which its error names.

use crate::output::{exit_on, try_write};
use crate::pool::Pool;
use crate::target_rule::{require_target_ignored, target_refusal};
use knowledge_architect_git::{
    add_branch_worktree, commit_of, delete_ref, ignores, is_branch_name, list_refs, ObjectId,
};
use std::io::{self, Write as _};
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
/// - `args.branch` is no valid branch name, or its directory name is `@`, or `GIT_INDEX_FILE` is
///   set;
/// - `target/` is not ignored in `root`, by the project's ignore files or the clone's
///   `.git/info/exclude`, since `git worktree remove` refuses a worktree holding an untracked
///   `target/`;
/// - `args.at`, or HEAD, names no commit;
/// - the branch exists, or the worktree's path exists.
///
/// An `Err` too where it wrote, having removed what it made, the error saying what is left:
///
/// - `root` lies in no repository, or git refuses the worktree before writing into its directory,
///   whose reason the error carries: the directory made for it is removed;
/// - git fails after it made the worktree, as a failing `post-checkout` hook makes it, or `target/`
///   is not ignored in the new worktree, at the commit: the worktree is removed, and the branch
///   while it still points at the commit it was made at.
///
/// If a checkout hook changes the requested branch, commit or tracked state,
/// retain the unexpected checkout for investigation and return an error.
///
/// Where its output cannot be written, it removes the worktree and its branch so, whose path its
/// caller never received, says on stderr what is left, then ends the process with exit 2, as `take`
/// ends its leases.
pub fn feature(root: &Path, args: &FeatureArgs) -> Result<ExitCode, String> {
    let made = feature_worktree(root, args)?;
    if let Err(e) = try_write(format_args!("{}\n", made_text(&made, &args.branch))) {
        // What the undo left is said on stderr, the one channel left; a failure to write it there
        // changes nothing the exit can still do.
        let left = undo(root, &made, &args.branch);
        let _ = writeln!(io::stderr(), "{left}");
        exit_on(&e);
    }
    Ok(ExitCode::SUCCESS)
}

/// Remove the worktree `made` and the branch `branch` this run made, the branch only while it is
/// still at the commit the run made it at: nothing else holds either, and a later run for the same
/// branch is then not refused by them. The text says what is left where a removal fails.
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

/// The verified registered feature or its prospective current path. For a
/// session that can outlive a worktree, use [`feature_paths`] instead.
///
/// # Errors
///
/// When `branch` is a name [`feature`] refuses, since such a name, `..` or the empty name, would
/// give a path that is no feature worktree's, such as the pool's own directory; and when git cannot
/// answer, with git's message.
pub fn feature_path(root: &Path, branch: &str) -> Result<PathBuf, String> {
    let candidates = feature_paths(root, branch)?;
    let Some(current) = candidates.first() else {
        return Err(format!("`{branch}` names no feature worktree"));
    };
    let registry =
        knowledge_architect_git::registered_worktrees(root).map_err(|e| e.to_string())?;
    let mut found = None;
    for row in registry
        .linked
        .iter()
        .filter(|row| candidates.contains(&row.path))
    {
        if found.is_some()
            || row.branch.as_deref() != Some(format!("refs/heads/{branch}").as_bytes())
        {
            return Err(format!("ambiguous feature worktree for {branch}"));
        }
        row.verify(&knowledge_architect_git::common_dir(root).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        found = Some(row.path.clone());
    }
    Ok(found.unwrap_or_else(|| current.clone()))
}

/// Both possible historical paths, even for a worktree removed since the session.
/// A label that cannot name a feature has no candidate paths.
///
/// # Errors
///
/// Returns Git discovery failures so a search cannot silently omit sessions.
pub fn feature_paths(root: &Path, branch: &str) -> Result<Vec<PathBuf>, String> {
    let valid = is_branch_name(root, branch)
        .map_err(|e| format!("cannot ask git whether `{branch}` is a branch name: {e}"))?;
    if !valid || dir_name(branch) == "@" {
        return Ok(Vec::new());
    }
    let pool = Pool::open(root)?;
    Ok(vec![
        features_path(&pool, branch),
        pool.legacy_features().join(dir_name(branch)),
    ])
}

fn features_path(pool: &Pool, branch: &str) -> PathBuf {
    pool.features().join(dir_name(branch))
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
    // git 2.53.0 makes the branch, then fails to add a worktree whose directory is named `@`,
    // leaving the branch and a record named `-`, measured; `@` is the one name whose directory is
    // `@`, since `a/@` becomes `a+@`.
    if dir_name(branch) == "@" {
        return Err(
            "the branch `@` would put the worktree in a directory named `@`, where git fails after \
             it makes the branch: name the branch otherwise. Nothing was written."
                .to_string(),
        );
    }
    // The exit removes the feature worktree with `git worktree remove`, which refuses one that
    // holds an untracked file: a `target/` no rule ignores would hold its build there. Asked here
    // before any write, and again in the new worktree, at the commit, once git has made it.
    let prefix = require_target_ignored(root, WORKTREE_REMOVE_WOULD_REFUSE)?;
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
    pool.require_allocation()?;
    let features = pool.features();
    let path = features_path(&pool, branch);

    let old = pool.legacy_features().join(dir_name(branch));
    if path.try_exists().map_err(|e| e.to_string())?
        || knowledge_architect_git::registered_worktrees(root)
            .map_err(|e| e.to_string())?
            .linked
            .iter()
            .any(|r| r.path == old || r.path == path)
        || !pool.reserve_feature(&dir_name(branch))?
    {
        return Err(format!(
            "a feature worktree already exists for {}",
            dir_name(branch)
        ));
    }
    // Create the worktree directory exclusively, as `take` creates a slot,
    // since git accepts an existing empty directory, so two runs never share one.
    std::fs::create_dir_all(&features)
        .map_err(|e| format!("cannot create {}: {e}", features.display()))?;
    match std::fs::create_dir(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(format!(
                "{} already exists: another feature worktree, or a branch whose name differs only \
                 by `/` and `+`, has it.",
                path.display()
            ));
        }
        Err(e) => return Err(format!("cannot create {}: {e}", path.display())),
    }
    if let Err(e) = add_branch_worktree(root, &path, branch, &commit) {
        // git can fail after it made the worktree and the branch: a `post-checkout` hook that
        // fails does so, measured with git 2.53.0. A linked worktree holds a `.git` file.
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
        // Still empty: git refused before it wrote into it. A failure to remove it is named, since
        // the directory then blocks the next run for that name.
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
    // A commit given by `--at`, or a rule the main checkout holds uncommitted, can leave `target/`
    // unignored in the new worktree while `root` ignores it.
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

/// What a `target/` left unignored breaks for a feature worktree.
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

    /// The claim: `feature_path` gives the path `feature` makes for a branch, and refuses a name
    /// `feature` refuses, whose path would be no feature worktree's: `..`, the pool's own directory,
    /// and the empty name, `features/` itself. Mutation checked, in `feature_path`:
    /// `if !valid || dir_name(branch) == "@" {` made `if dir_name(branch) == "@" {`; caught.
    #[test]
    fn feature_path_is_the_feature_worktree_s_and_refuses_a_name_feature_refuses() {
        let repo = Repo::new("feature-path");
        let path = feature_path(&repo.root(), "feat/x").expect("a path");
        assert_eq!(path, repo.working_dir().join("features").join("feat+x"));
        for name in ["..", "", "@"] {
            assert!(
                feature_path(&repo.root(), name).is_err(),
                "{name:?} refused"
            );
        }
    }

    /// The claim: `feature` makes `.knowledge-architect/worktrees/features/<name>`, `/` made `+`, on a new branch
    /// at HEAD of the worktree it runs in, or at `--at`, and prints its absolute path alone on the
    /// first line, then the branch and the commit. Mutation checked, in `dir_name`:
    /// `branch.replace('/', "+")` made `branch.to_string()`; caught.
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

    /// The claim: a branch that exists, a name git refuses as a branch's, the branch `@`, whose
    /// directory git cannot add, and a `target/` no rule ignores are each refused, writing no
    /// directory and no branch; the second of two runs naming one branch is refused. Mutations
    /// checked, in `feature_worktree`: `if !valid {` made `if false {`; caught.
    /// `existing.iter().any(|r| r.name == full)` made `false`; caught. `if dir_name(branch) == "@" {`
    /// made `if false {`; caught. And in `require_target_ignored` of the module `target_rule`:
    /// `if !ignored {` made `if false {`; caught, as the take's refusal test catches it.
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

    /// The claim: where `target/` is ignored in `root` but not in the new worktree at its commit, a
    /// commit given by `--at` that holds no target rule or a rule `root` holds uncommitted, the run is
    /// refused and removes the worktree and the branch it made, so a run with a commit that ignores
    /// it then succeeds under the same name. Mutation checked, in `feature_worktree`: the answer
    /// of `ignores` in the new worktree made `true` by `.map(|_| true)`; caught. And in `undo`: the call
    /// `delete_ref(root, &format!("refs/heads/{branch}"), &old)` made `Ok(())`; caught.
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

    /// The claim: where git fails after it made the worktree and the branch, as a `post-checkout`
    /// hook that exits 1 makes it, the run is refused and removes both, so a run with the hook gone
    /// succeeds under the same name. Mutation checked, in `feature_worktree`: the test
    /// `if path.join(".git").exists() {` made `if false {`; caught.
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

    /// The claim: for a project in a subdirectory of its repository, the question in the new
    /// worktree names the project's `target/` under its prefix, so a run from that project, whose
    /// rule ignores it there, makes the worktree. Mutation checked, in `feature_worktree`: the
    /// question `ignores(&made.path, &format!("{prefix}target/"))` made `ignores(&made.path,
    /// "target/")`; caught.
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

    /// The claim: where git cannot answer in the new worktree whether `target/` is ignored, the run
    /// is refused and removes the worktree and its branch: at a commit where the project's
    /// directory is a symbolic link, git refuses a path beyond it. Mutation checked, in
    /// `feature_worktree`: the `undo` of the arm `Err(e) =>` of that question made
    /// `String::new()`; caught.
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

    /// The claim: where `git worktree remove` refuses, `undo` keeps the branch, which the worktree
    /// still holds, and says that neither was removed. Mutation checked, in `undo`: its
    /// `return format!(` on that refusal made `let _ = format!(`; caught.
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

    /// The claim: the worktree's directory is created exclusively, so a directory already at the
    /// path, empty, which git would accept, is refused with no branch created. Mutation checked,
    /// in `feature_worktree`: `std::fs::create_dir(&path)` made `std::fs::create_dir_all(&path)`,
    /// which accepts an existing directory; caught.
    #[test]
    fn an_empty_directory_at_the_path_is_refused_and_no_branch_made() {
        let repo = Repo::new("feature-exclusive");
        let path = repo.working_dir().join("features").join("a+b");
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
        assert!(!repo.working_dir().join("features").join("a+b").exists());
        assert!(!branch_exists(&repo, "a/b"));
    }

    /// The claim: a take run in a feature worktree leases a slot of the one pool, under
    /// `path@agent-config@worktrees/slots/`, and `list` and `prune` neither list nor remove a feature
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
        let worktrees = repo.working_dir().join("slots");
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
