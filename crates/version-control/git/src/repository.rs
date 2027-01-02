//! Questions about the repository that a directory lies in, and about what is not committed there.
//!
//! A function here that reads the index or compares files with it refuses to run while
//! `GIT_INDEX_FILE` is set, per `design@git@index-file-variable-kept`. A new one has to call
//! `refuse_index_file` itself.

use crate::invocation::git;
#[cfg(doc)]
use crate::invocation::Invocation;
use crate::objects::{printed_id, ObjectId};
use crate::worktree::refuse_index_file;
use std::io;
use std::path::{Path, PathBuf};

/// Whether `dir`, an existing directory, lies in a working tree. Inside a `.git` directory or a
/// bare repository it does not.
///
/// A repository that git refuses because another user owns it is an error, since `dir` may well lie
/// in a working tree. A `.git` file that leads to a directory that is gone gives `false`, because
/// git then says "not a git repository" as well (2.53.0).
///
/// # Errors
///
/// Git cannot start, or fails and does not say that there is no repository, as
/// [`Invocation::output`] describes.
pub fn inside_work_tree(dir: &Path) -> io::Result<bool> {
    Ok(top_level(dir)?.is_some())
}

/// The top of the working tree that `dir`, an existing directory, lies in, with `/` between
/// segments on every system. `None` where [`inside_work_tree`] says no.
///
/// # Errors
///
/// Those of [`inside_work_tree`].
pub fn top_level(dir: &Path) -> io::Result<Option<PathBuf>> {
    // Both questions are needed. With `core.worktree` set, `--show-toplevel` also names a working
    // tree that `dir` lies outside of.
    let asked = git(dir)
        .args(["rev-parse", "--is-inside-work-tree", "--show-toplevel"])
        .env("LC_ALL", "C")
        .output();
    let out = match asked {
        Ok(out) => out,
        // Git exits 128 for "no" as well as for a failure, per
        // `grounding@version-control@exit-codes`, so its message has to tell them apart. `LC_ALL`
        // keeps git from translating it. The first is said outside every repository, the second in
        // a bare one and inside `.git`.
        Err(e) => {
            let said = e.to_string();
            let no = said.contains("not a git repository")
                || said.contains("this operation must be run in a work tree");
            return if no { Ok(None) } else { Err(e) };
        }
    };
    // Kept as bytes, per `design@git@a-path-is-bytes`. Decoding a name that is not UTF-8 gives a
    // directory that does not exist, where no later git call can start.
    Ok(out
        .strip_prefix(b"true\n")
        .map(|top| crate::invocation::as_path(top.strip_suffix(b"\n").unwrap_or(top))))
}

/// Whether the clone that `root` lies in was cut by `--depth` or `--shallow-since`. Ask this when
/// two commits have no merge base. In a shallow clone their common commit may be cut off, and
/// `git fetch --unshallow` brings it back, per `grounding@version-control@shallow-clones`.
///
/// # Errors
///
/// Git fails, with its reason, or answers neither `true` nor `false`.
pub fn is_shallow(root: &Path) -> io::Result<bool> {
    let out = git(root)
        .args(["rev-parse", "--is-shallow-repository"])
        .output()?;
    match String::from_utf8_lossy(&out).trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(io::Error::other(format!(
            "`git rev-parse --is-shallow-repository` printed `{other}`, neither `true` nor `false`"
        ))),
    }
}

/// The paths that are not clean in the worktree `root` lies in, spelled from its top, in git's
/// order. Empty for a clean worktree.
///
/// A path is listed if its file differs from HEAD in the index or on disk, or if it is untracked
/// and no ignore rule covers it, the user's own ignore file aside. An untracked file is listed
/// itself and not by its directory. A submodule is listed if its commit or its tracked files
/// differ, whatever the configuration says. An untracked file inside one is not reported.
///
/// **An edit can be missing here.** Git does not report one to a file marked `assume-unchanged` or
/// `skip-worktree`. Ask [`hidden_index_entries`] or [`hidden_files`] too before you conclude that
/// there is nothing to lose.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason.
pub fn worktree_clean(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    refuse_index_file("asking which paths of the worktree are not clean")?;
    let out = git(root)
        .args([
            // A plain `git status` can write the index, per
            // `grounding@version-control@hidden-index-state`.
            "--no-optional-locks",
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=untracked",
        ])
        .output()?;
    status_paths(&out)
}

/// The index entries marked `assume-unchanged` or `skip-worktree`, in the whole worktree that
/// `root` lies in, spelled from its top. `git status` and [`worktree_clean`] do not report an edit
/// to them. An entry is listed whether or not its file differs or exists.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - `root` lies in no working tree.
/// - Git fails, with its reason, or prints an entry that cannot be read.
pub fn hidden_index_entries(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    Ok(hidden_below_top(root)?.1)
}

/// The top of the worktree that `root` lies in, and its [`hidden_index_entries`].
fn hidden_below_top(root: &Path) -> io::Result<(PathBuf, Vec<Vec<u8>>)> {
    refuse_index_file("asking which index entries git status does not report")?;
    let top = top_level(root)?.ok_or_else(|| {
        io::Error::other(format!(
            "`{}` lies in no work tree, so no index entry of it can be hidden",
            root.display()
        ))
    })?;
    // Asked at the top, since `ls-files` lists only what is below its directory.
    let out = git(&top).args(["ls-files", "-v", "-z"]).output()?;
    let hidden = hidden_paths(&out)?;
    Ok((top, hidden))
}

/// The files of [`hidden_index_entries`] that exist, and so can hold an edit that git does not
/// report, spelled from the top of the worktree. A sparse checkout marks the files it leaves out,
/// and those do not exist.
///
/// # Errors
///
/// Those of [`hidden_index_entries`].
pub fn hidden_files(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    let (top, mut hidden) = hidden_below_top(root)?;
    hidden.retain(|entry| {
        top.join(crate::invocation::as_path(entry))
            .symlink_metadata()
            .is_ok()
    });
    Ok(hidden)
}

/// The marked paths in the output of `git ls-files -v -z`. `tagged_entries` explains the letters.
fn hidden_paths(out: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    Ok(crate::snapshot::tagged_entries(out)?
        .into_iter()
        .filter(|(tag, _)| tag.is_ascii_lowercase() || *tag == b'S')
        .map(|(_, path)| path.to_vec())
        .collect())
}

/// What is untracked below `root`, ignored or not, spelled from `root`, in git's order. A directory
/// without tracked files is one entry that ends in `/`, even an empty one. Its files are not
/// listed, which keeps a large build directory cheap.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set. Nothing has run then.
/// - Git fails, with its reason.
pub fn untracked_entries(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    refuse_index_file("asking which entries of the worktree are untracked")?;
    let out = git(root)
        .args(["ls-files", "-z", "--others", "--directory"])
        .output()?;
    Ok(crate::invocation::nul_separated(&out)
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect())
}

/// What git would have to replace on disk to write `path`, spelled from `root`. It is the file or
/// link that stands where `path` needs a directory, or else whatever is at `path` itself. `None` if
/// nothing is there. It can be tracked, untracked or a directory.
///
/// # Errors
///
/// The file system cannot be read.
pub fn standing_at(root: &Path, path: &[u8]) -> io::Result<Option<Vec<u8>>> {
    let parents = (0..path.len()).filter(|at| path[*at] == b'/');
    for end in parents.chain([path.len()]) {
        // From the top down, since a link would lead further lookups out of the worktree.
        match root
            .join(crate::invocation::as_path(&path[..end]))
            .symlink_metadata()
        {
            Ok(found) if found.is_dir() && end < path.len() => {}
            Ok(_) => return Ok(Some(path[..end].to_vec())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}

/// The paths in the output of `git status --porcelain -z`. An entry is two letters, a space and a
/// path. After a rename or a copy the old path follows as a field of its own, which is skipped.
/// Either letter can say so. A file renamed on disk and announced with `git add -N` sets the
/// second.
///
/// # Errors
///
/// An entry of another shape.
fn status_paths(out: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    let mut paths = Vec::new();
    let mut fields = out.split(|b| *b == 0).filter(|f| !f.is_empty());
    while let Some(entry) = fields.next() {
        let [x, y, b' ', path @ ..] = entry else {
            return Err(io::Error::other(format!(
                "`git status --porcelain -z` printed the entry `{}`, which holds no status",
                String::from_utf8_lossy(entry)
            )));
        };
        paths.push(path.to_vec());
        if matches!(x, b'R' | b'C') || matches!(y, b'R' | b'C') {
            fields.next();
        }
    }
    Ok(paths)
}

/// The first three numbers of a git version. The order of the fields decides how two compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitVersion {
    /// The major version.
    pub major: u32,
    /// The minor version.
    pub minor: u32,
    /// The patch version, 0 where git prints none.
    pub patch: u32,
}

impl std::fmt::Display for GitVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The version in the line that `git --version` prints. Packagers add to it, as in
/// `git version 2.39.5 (Apple Git-154)` and `git version 2.45.1.windows.1`. `None` for a line of
/// another shape.
pub(crate) fn parse_version(line: &str) -> Option<GitVersion> {
    let word = line
        .trim()
        .strip_prefix("git version ")?
        .split_whitespace()
        .next()?;
    let mut parts = word.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    // In `2.45.windows.1` the third part is no number.
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    Some(GitVersion {
        major,
        minor,
        patch,
    })
}

/// The version of git.
///
/// # Errors
///
/// Git fails, with its reason, or prints no version that can be read.
pub(crate) fn version(root: &Path) -> io::Result<GitVersion> {
    let out = git(root).args(["--version"]).output()?;
    let line = String::from_utf8_lossy(&out);
    parse_version(&line).ok_or_else(|| {
        io::Error::other(format!(
            "`git --version` printed `{}`, which names no version",
            line.trim()
        ))
    })
}

/// Make a repository in the existing directory `dir`, without a commit and with HEAD on `main`.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn init_repository(dir: &Path) -> io::Result<()> {
    git(dir)
        .args(["init", "-q", "--initial-branch=main"])
        .output()
        .map(|_| ())
}

/// The full id of the commit that `revision` names. A tag gives its commit, and `:/<text>` works
/// too. A revision that begins with `-` is not read as an option.
///
/// # Errors
///
/// `revision` names nothing, a range, or something without a commit such as a tree, or git fails
/// for another reason. The error carries what git says.
pub fn commit_of(root: &Path, revision: &str) -> io::Result<ObjectId> {
    // The commit is asked for in a second step. `:/<text>` takes everything to the end of the
    // revision as the text to find, so a `^{commit}` written after it would become part of the
    // text.
    let object = object_of(root, revision)?;
    object_of(root, &format!("{object}^{{commit}}"))
}

fn object_of(root: &Path, revision: &str) -> io::Result<ObjectId> {
    let out = git(root)
        .args(["rev-parse", "--verify", "--end-of-options", revision])
        .output()?;
    printed_id(&out, "`git rev-parse`")
}

/// What [`resolve_revision`] gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// The commit. A tag gives the commit it points to.
    pub commit: ObjectId,
    /// The full name of the ref, such as `refs/remotes/origin/main` for `origin/main`. For `HEAD`
    /// it is the branch, and a symbolic ref is followed to its end. `None` for everything that is
    /// not one ref below `refs/`, such as an id, `HEAD~1`, a detached HEAD, `ORIG_HEAD` or a name
    /// that several refs share.
    pub ref_name: Option<String>,
}

/// The commit that `revision` names and the full name of its ref, both from one run of git. With
/// two runs, a ref that moves in between would give the commit of one state and the name of
/// another.
///
/// A ref whose short name begins with `-` has to be given by its full name.
///
/// # Errors
///
/// - `revision` is empty or begins with `-`. Nothing has run then.
/// - It names nothing, a range, several commits, or something without a commit such as a tree.
/// - Git fails, with its reason.
pub fn resolve_revision(root: &Path, revision: &str) -> io::Result<Resolved> {
    if revision.is_empty() || revision.starts_with('-') {
        return Err(io::Error::other(format!(
            "`{revision}` is no revision this resolves: a revision does not start with `-` and is \
             not empty; name a ref whose short name starts with `-` by its full name"
        )));
    }
    // The first `revision` stands before any option, so git would read one with a `-` as an option.
    // The `--` makes git refuse a word that names no revision, which it would otherwise take for a
    // path. Git prints it as the last line.
    let out = git(root)
        .args([
            "rev-parse",
            revision,
            "--symbolic-full-name",
            revision,
            "--",
        ])
        .output()?;
    let (object, name) = resolved_lines(&String::from_utf8_lossy(&out)).ok_or_else(|| {
        io::Error::other(format!(
            "`{revision}` names no single revision: `git rev-parse` printed `{}`",
            String::from_utf8_lossy(&out).trim()
        ))
    })?;
    Ok(Resolved {
        commit: object_of(root, &format!("{object}^{{commit}}"))?,
        ref_name: name,
    })
}

/// The id and the ref name in what `git rev-parse <revision> --symbolic-full-name <revision> --`
/// printed, which is the id, at most one name, and `--`. A name counts only if it begins with
/// `refs/`, since a detached HEAD prints `HEAD`. `None` for a range, whose second id begins with
/// `^`, and for several commits such as `<merge>^@`, whose second line is an id too (git 2.53.0).
fn resolved_lines(printed: &str) -> Option<(ObjectId, Option<String>)> {
    let mut lines: Vec<&str> = printed.lines().collect();
    if lines.last() != Some(&"--") {
        return None;
    }
    lines.pop();
    let (first, rest) = lines.split_first()?;
    let object = ObjectId::from_hex(first)?;
    match rest {
        [] => Some((object, None)),
        [name] if !name.starts_with('^') && ObjectId::from_hex(name).is_none() => Some((
            object,
            name.starts_with("refs/").then(|| (*name).to_string()),
        )),
        _ => None,
    }
}

/// The path of `dir` from the top of its worktree, with `/` between its parts and at its end. The
/// same path names the same directory in every worktree of the repository.
///
/// It is empty at the top, and also in a bare repository or a `.git` directory, which have no
/// worktree.
///
/// # Errors
///
/// `dir` lies in no repository, git fails for another reason, or the path is not UTF-8, per
/// `issue@git@a-non-utf-8-directory-breaks-some-commands`.
pub fn worktree_prefix(dir: &Path) -> io::Result<String> {
    let out = git(dir).args(["rev-parse", "--show-prefix"]).output()?;
    let bytes = out.strip_suffix(b"\n").unwrap_or(&out);
    String::from_utf8(bytes.to_vec()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// The id of what `expression` names, or `None` if it names nothing, such as `HEAD` before the
/// first commit or the parent of a root commit. Where a name has to exist, use [`commit_of`] or
/// [`resolve_revision`].
///
/// A branch whose ref file is damaged gives `None` too, since git exits 1 for it without a word
/// (2.53.0).
///
/// # Errors
///
/// Git fails, with its reason.
pub fn rev_parse(root: &Path, expression: &str) -> io::Result<Option<ObjectId>> {
    let out = git(root)
        .args(["rev-parse", "--verify", "--quiet", expression])
        .accept(1)
        .output()?;
    if out.is_empty() {
        return Ok(None);
    }
    printed_id(&out, "`git rev-parse`").map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, isolated_repository, scratch_repository, write};
    use crate::snapshot::tests::link_file;

    /// Either letter can announce a rename, and the field after it is the old path and not an
    /// entry.
    #[test]
    fn the_status_paths_skip_a_rename_s_original() {
        let out = b"R  new.md\0old.md\0 R moved.md\0kept.md\0 M a.md\0?? dir/u.md\0";
        assert_eq!(
            status_paths(out).expect("paths"),
            vec![
                b"new.md".to_vec(),
                b"moved.md".to_vec(),
                b"a.md".to_vec(),
                b"dir/u.md".to_vec()
            ]
        );
        assert!(status_paths(b"").expect("none").is_empty());
        assert!(status_paths(b"M\0").is_err());
    }

    /// Followed, a link such as an ignored `target` would seem to be a directory or nothing, and
    /// git would replace it without a word.
    #[test]
    fn a_link_stands_where_a_path_needs_a_directory() {
        let scratch = tempfile::TempDir::with_prefix("klarch-git-standing-").expect("a directory");
        link_file("elsewhere", scratch.path().join("local"));
        assert_eq!(
            standing_at(scratch.path(), b"local/x").expect("read"),
            Some(b"local".to_vec())
        );
    }

    #[test]
    fn the_paths_not_clean_are_the_modified_the_staged_and_the_untracked() {
        let scratch = isolated_repository("unclean");
        let repo = scratch.path();
        write(repo, ".gitignore", "target/\n");
        write(repo, "a.md", "a\n");
        write(repo, "b.md", "b\n");
        commit_all(repo, "c");
        assert!(worktree_clean(repo).expect("clean").is_empty());
        write(repo, "a.md", "changed\n");
        write(repo, "b.md", "staged\n");
        git(repo).args(["add", "b.md"]).output().expect("add");
        write(repo, "new/u.md", "u\n");
        write(repo, "target/x", "x\n");
        assert_eq!(
            worktree_clean(repo).expect("paths"),
            vec![b"a.md".to_vec(), b"b.md".to_vec(), b"new/u.md".to_vec()]
        );
    }

    /// Both marks together give `s`, and an entry in conflict gives `M`. An entry that cannot be
    /// read is an error, since leaving it out could hide somebody's edit.
    #[test]
    fn the_hidden_paths_are_the_assume_unchanged_and_the_skip_worktree() {
        let out = b"H plain\0h assumed\0S skipped\0s both\0M unmerged\0";
        assert_eq!(
            hidden_paths(out).expect("paths"),
            vec![b"assumed".to_vec(), b"skipped".to_vec(), b"both".to_vec()]
        );
        assert!(hidden_paths(b"").expect("none").is_empty());
        assert!(hidden_paths(b"H\0").is_err());
        assert!(hidden_paths(b"hx\0").is_err());
    }

    /// `git status` misses both edits, which is why [`hidden_index_entries`] exists. A caller that
    /// asks only [`worktree_clean`] would miss them.
    #[test]
    fn an_edit_behind_a_mark_is_hidden_and_status_misses_it() {
        let scratch = isolated_repository("hidden");
        let repo = scratch.path();
        for name in ["a.md", "b.md", "c.md"] {
            write(repo, name, "x\n");
        }
        commit_all(repo, "c");
        assert!(hidden_index_entries(repo).expect("none").is_empty());
        git(repo)
            .args(["update-index", "--assume-unchanged", "a.md"])
            .output()
            .expect("assume");
        git(repo)
            .args(["update-index", "--skip-worktree", "b.md"])
            .output()
            .expect("skip");
        write(repo, "a.md", "edited\n");
        write(repo, "b.md", "edited\n");
        assert!(worktree_clean(repo).expect("status").is_empty());
        assert_eq!(
            hidden_index_entries(repo).expect("hidden"),
            vec![b"a.md".to_vec(), b"b.md".to_vec()]
        );
    }

    /// `ls-files` lists only what is below its directory. Asked in `sub`, it would miss the mark at
    /// the top.
    #[test]
    fn the_hidden_entries_of_the_whole_worktree_are_listed_from_below_its_top() {
        let scratch = isolated_repository("hidden-below");
        let repo = scratch.path();
        for name in ["top.md", "sub/inner.md", "both.md"] {
            write(repo, name, "x\n");
        }
        commit_all(repo, "c");
        git(repo)
            .args(["update-index", "--skip-worktree", "top.md"])
            .output()
            .expect("skip");
        git(repo)
            .args(["update-index", "--assume-unchanged", "sub/inner.md"])
            .output()
            .expect("assume");
        // Two commands, since git 2.53.0 sets only one of the marks when both options are given at
        // once, and the entry would then not read `s`.
        git(repo)
            .args(["update-index", "--assume-unchanged", "both.md"])
            .output()
            .expect("assume both");
        git(repo)
            .args(["update-index", "--skip-worktree", "both.md"])
            .output()
            .expect("skip both");
        assert_eq!(
            hidden_index_entries(&repo.join("sub")).expect("hidden"),
            vec![
                b"both.md".to_vec(),
                b"sub/inner.md".to_vec(),
                b"top.md".to_vec()
            ]
        );
    }

    /// The files of a large build directory must not be listed one by one.
    #[test]
    fn the_untracked_entries_are_files_and_whole_directories_ignored_or_not() {
        let scratch = isolated_repository("untracked");
        let repo = scratch.path();
        write(repo, ".gitignore", "target/\nlocal.md\n");
        write(repo, "a.md", "a\n");
        commit_all(repo, "c");
        assert!(untracked_entries(repo).expect("none").is_empty());
        write(repo, "local.md", "mine\n");
        write(repo, "target/x/y", "y\n");
        write(repo, "u.md", "u\n");
        assert_eq!(
            untracked_entries(repo).expect("entries"),
            vec![b"local.md".to_vec(), b"target/".to_vec(), b"u.md".to_vec()]
        );
    }

    /// A packager's suffix can stand where the third number would be.
    #[test]
    fn a_version_is_read_from_the_line_git_prints() {
        let v = |major, minor, patch| GitVersion {
            major,
            minor,
            patch,
        };
        assert_eq!(parse_version("git version 2.53.0\n"), Some(v(2, 53, 0)));
        assert_eq!(
            parse_version("git version 2.39.5 (Apple Git-154)"),
            Some(v(2, 39, 5))
        );
        assert_eq!(
            parse_version("git version 2.45.windows.1"),
            Some(v(2, 45, 0))
        );
        assert_eq!(parse_version("git version 2.40"), Some(v(2, 40, 0)));
        assert_eq!(parse_version("hub version 2.40.0"), None);
        assert_eq!(parse_version("git version x.40.0"), None);
        assert!(v(2, 39, 9) < v(2, 40, 0) && v(2, 40, 0) < v(2, 40, 1) && v(3, 0, 0) > v(2, 99, 0));
    }

    #[test]
    fn a_worktree_prefix_is_the_path_from_the_top() {
        let scratch = scratch_repository("worktree-prefix");
        let repo = scratch.path();
        write(repo, "sub/deeper/a.md", "# A\n");
        assert_eq!(worktree_prefix(repo).expect("the top"), "");
        assert_eq!(
            worktree_prefix(&repo.join("sub/deeper")).expect("a subdirectory"),
            "sub/deeper/"
        );
        let outside = tempfile::TempDir::with_prefix("klarch-git-prefix-nonrepo-")
            .expect("a scratch directory");
        assert!(worktree_prefix(outside.path()).is_err());
        // macOS refuses such a name, per `design@knowledge-architect@platform-skips`. The path
        // should be answered one day, per `issue@git@a-non-utf-8-directory-breaks-some-commands`, and never
        // decoded with replacement characters.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            let name = std::ffi::OsStr::from_bytes(b"p\xff");
            std::fs::create_dir(repo.join(name)).unwrap();
            assert!(worktree_prefix(&repo.join(name)).is_err());
        }
    }

    /// `:/<text>` finds nothing if `^{commit}` is written behind it. Read as an option, `-q` would
    /// be refused without a reason.
    #[test]
    fn a_revision_resolves_to_its_one_commit_or_is_refused_with_git_s_reason() {
        let scratch = scratch_repository("commit-of");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "the first commit"])
            .output()
            .expect("a commit");
        let head = commit_of(repo, "HEAD").expect("HEAD");
        assert_eq!(commit_of(repo, ":/the first").expect("a search"), head);
        for refused in ["HEAD..HEAD", "nowhere-at-all", "HEAD^{tree}", "-q"] {
            let e = commit_of(repo, refused).expect_err(refused).to_string();
            assert!(e.contains("Needed a single revision"), "{refused}: {e}");
        }
    }

    /// Taken for "names nothing", a failure would make `commits` judge a message without the tree of
    /// its parent.
    #[test]
    fn a_name_of_nothing_is_none_and_a_failure_of_git_is_an_error() {
        let scratch = scratch_repository("rev-parse");
        assert_eq!(rev_parse(scratch.path(), "HEAD").expect("asked"), None);
        let outside = tempfile::TempDir::with_prefix("klarch-git-rev-parse-").expect("a directory");
        let e = rev_parse(outside.path(), "HEAD").expect_err("no repository");
        assert!(e.to_string().contains("not a git repository"), "{e}");
    }

    /// Two of these could pass for one revision. `<id>..<id>` names no ref at either end, and
    /// `<merge>^@` names two commits. The tag is annotated, so its own id is not that of the
    /// commit.
    #[test]
    fn a_revision_resolves_once_to_its_commit_and_the_ref_it_names() {
        let scratch = scratch_repository("resolve");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        for subject in ["first", "second"] {
            git(repo)
                .args(["commit", "-q", "--allow-empty", "-m", subject])
                .output()
                .expect("a commit");
        }
        let id = |r: &str| commit_of(repo, r).expect("a commit");
        let (head, first) = (id("HEAD"), id("HEAD~1"));
        git(repo)
            .args(["update-ref", "refs/remotes/origin/main", first.as_str()])
            .output()
            .expect("a remote-tracking ref");
        git(repo)
            .args(["tag", "-a", "-m", "a tag", "v1", first.as_str()])
            .output()
            .expect("an annotated tag");
        let branch = String::from_utf8_lossy(
            &git(repo)
                .args(["symbolic-ref", "HEAD"])
                .output()
                .expect("the branch"),
        )
        .trim()
        .to_string();
        for (revision, commit, name) in [
            ("origin/main", &first, Some("refs/remotes/origin/main")),
            ("v1", &first, Some("refs/tags/v1")),
            ("HEAD", &head, Some(branch.as_str())),
            ("HEAD~1", &first, None),
            (head.as_str(), &head, None),
            (":/first", &first, None),
        ] {
            assert_eq!(
                resolve_revision(repo, revision).expect(revision),
                Resolved {
                    commit: commit.clone(),
                    ref_name: name.map(str::to_string)
                },
                "{revision}"
            );
        }
        git(repo)
            .args(["checkout", "-q", "--detach"])
            .output()
            .expect("a detached HEAD");
        assert_eq!(
            resolve_revision(repo, "HEAD").expect("HEAD"),
            Resolved {
                commit: head.clone(),
                ref_name: None
            }
        );
        let merge = String::from_utf8_lossy(
            &git(repo)
                .args(["commit-tree", "HEAD^{tree}", "-p", head.as_str(), "-p"])
                .args([first.as_str(), "-m", "a merge"])
                .output()
                .expect("a merge commit"),
        )
        .trim()
        .to_string();
        for refused in [
            "HEAD~1..HEAD",
            &format!("{first}..{head}"),
            &format!("{merge}^@"),
            "nowhere-at-all",
            "HEAD^{tree}",
        ] {
            assert!(resolve_revision(repo, refused).is_err(), "{refused}");
        }
        let outside = tempfile::TempDir::with_prefix("klarch-git-resolve-").expect("a directory");
        for refused in ["-q", ""] {
            let e = resolve_revision(outside.path(), refused)
                .expect_err(refused)
                .to_string();
            assert!(e.contains("does not start with `-`"), "{refused}: {e}");
        }
    }

    /// In a bare repository `--show-toplevel` fails, and that must not be reported as a failure of
    /// git.
    #[test]
    fn the_top_level_is_none_outside_a_work_tree_and_in_a_bare_repository() {
        let scratch = scratch_repository("top-level");
        let repo = scratch.path();
        write(repo, "sub/a.md", "# A\n");
        let top = top_level(&repo.join("sub"))
            .expect("asked")
            .expect("a work tree");
        assert_eq!(
            top.canonicalize().expect("the top"),
            repo.canonicalize().expect("the repository")
        );
        let outside =
            tempfile::TempDir::with_prefix("klarch-git-top-nonrepo-").expect("a directory");
        assert_eq!(top_level(outside.path()).expect("asked"), None);
        let bare = tempfile::TempDir::with_prefix("klarch-git-top-bare-").expect("a directory");
        git(bare.path())
            .args(["init", "-q", "--bare"])
            .output()
            .expect("a bare repository");
        assert_eq!(top_level(bare.path()).expect("asked"), None);
        assert_eq!(top_level(&repo.join(".git")).expect("asked"), None);
        // Git names the working tree here, and `sub` lies outside of it.
        git(repo)
            .args(["config", "core.worktree"])
            .args([outside.path()])
            .output()
            .expect("a working tree elsewhere");
        assert_eq!(top_level(&repo.join("sub")).expect("asked"), None);
    }

    /// Git has to be able to start in the answer, so a name that is not UTF-8 must keep its bytes.
    /// Windows and macOS refuse such a name, per `design@knowledge-architect@platform-skips`.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_top_level_of_a_work_tree_is_its_path_as_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let scratch = tempfile::TempDir::with_prefix("klarch-git-top-bytes-").expect("a directory");
        let repo = scratch.path().join(std::ffi::OsStr::from_bytes(b"r\xff"));
        std::fs::create_dir(&repo).expect("the repository's directory");
        git(&repo)
            .args(["init", "-q"])
            .output()
            .expect("a repository");
        let top = top_level(&repo).expect("asked").expect("a work tree");
        assert_eq!(
            top.canonicalize().expect("the top exists"),
            repo.canonicalize().expect("the repository")
        );
        assert_eq!(
            hidden_index_entries(&repo).expect("listed"),
            Vec::<Vec<u8>>::new()
        );
    }

    #[test]
    fn a_clone_cut_by_a_depth_is_shallow() {
        let scratch = scratch_repository("shallow-source");
        let repo = scratch.path();
        for n in ["1", "2"] {
            write(repo, "a.md", n);
            git(repo).args(["add", "-A"]).output().expect("staged");
            git(repo)
                .args(["commit", "-qm", n])
                .output()
                .expect("a commit");
        }
        assert!(!is_shallow(repo).expect("asked"));
        let into = tempfile::TempDir::with_prefix("klarch-git-shallow-").expect("a directory");
        let clone = into.path().join("clone");
        let url = format!("file://{}", repo.display());
        git(into.path())
            .args(["clone", "-q", "--depth", "1", &url, "clone"])
            .output()
            .expect("a shallow clone");
        assert!(is_shallow(&clone).expect("asked"));
    }
}
