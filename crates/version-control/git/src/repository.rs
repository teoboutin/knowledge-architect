//! What git says of the repository a directory lies in: whether the directory is inside a work
//! tree, the top of that work tree, the repository's creation, the directory's path from its worktree's top, the main
//! worktree's path, the commit a revision names, alone or with the full name of the ref it names,
//! whether the clone is shallow, the paths of its worktree that are not clean, the index entries
//! git status does not report, and the version of
//! the git that serves it.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.

use crate::invocation::git;
#[cfg(doc)]
use crate::invocation::Invocation;
use crate::objects::{printed_id, ObjectId};
use crate::worktree::refuse_index_file;
use std::io;
use std::path::{Path, PathBuf};

/// Whether `dir`, an existing directory, lies inside a git working tree.
///
/// Inside a repository's own `.git` directory git prints `false`, which is not a working tree
/// either. Outside every repository it exits 128 saying "not a git repository", which is the one
/// failure that answers the question: git exits 128 on every fatal error, a repository it refuses
/// as owned by another user included, and that one is `Err`, since the directory may well lie
/// inside a working tree. The message is read in the C locale, which git does not translate.
///
/// # Errors
///
/// An `Err` where git cannot start, and where it fails for any reason but `dir` lying outside
/// every repository, a repository it refuses as owned by another user included, as
/// [`Invocation::output`] says.
pub fn inside_work_tree(dir: &Path) -> io::Result<bool> {
    match git(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .env("LC_ALL", "C")
        .output()
    {
        Ok(out) => Ok(String::from_utf8_lossy(&out).trim() == "true"),
        Err(e) if e.to_string().contains("not a git repository") => Ok(false),
        Err(e) => Err(e),
    }
}

/// The top of the work tree `dir`, an existing directory, lies in, as `git rev-parse
/// --show-toplevel` prints it, `/` between segments on every system; `None` where `dir` lies in no
/// work tree, inside a bare repository or a `.git` directory included.
///
/// [`inside_work_tree`] is asked first, since `--show-toplevel` exits 128 both outside every
/// repository and in a bare one, as it does on every other fatal error.
///
/// # Errors
///
/// [`inside_work_tree`]'s `Err` is this function's; a failure of `git rev-parse --show-toplevel`
/// is an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn top_level(dir: &Path) -> io::Result<Option<PathBuf>> {
    if !inside_work_tree(dir)? {
        return Ok(None);
    }
    let out = git(dir).args(["rev-parse", "--show-toplevel"]).output()?;
    // The path is git's bytes, per `design@git@a-path-is-bytes`: decoded, a byte no UTF-8 decoding
    // accepts names a directory that does not exist, in which a later question of git cannot start.
    Ok(Some(crate::invocation::as_path(
        out.strip_suffix(b"\n").unwrap_or(&out),
    )))
}

/// Whether the repository `root` lies in is a shallow clone, whose history stops at the commits a
/// `--depth` or a `--shallow-since` cut it at, as `git rev-parse --is-shallow-repository` answers.
/// A caller that finds no merge base of two commits tells by it a clone cut above their common
/// commit, which `git fetch --unshallow` repairs, from two histories that share none.
///
/// # Errors
///
/// `root` in no repository, or any other failure of `git rev-parse`, or an answer that is neither
/// `true` nor `false`: an `Err` carrying git's reason or the answer, as [`Invocation::output`]
/// says; never read as a clone that is not shallow.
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

/// Each path of the worktree `root` lies in that is not clean, as git spells it from the worktree's
/// top, in git's order; empty for a clean worktree. A path is not clean where its file differs from
/// HEAD in the index or in the working tree, or where it is untracked and no ignore rule covers it:
/// `git --no-optional-locks status --porcelain -z --untracked-files=all`. An untracked file is named
/// itself, never its directory. The ignore rules are those every invocation reads, the per-user
/// ignore file it pins among them, as the crate documentation says.
///
/// `--no-optional-locks`, since a plain `git status` rewrites the index when its cached stat data
/// is stale, as `grounding@version-control@status-writes` reads git's documentation, and a question writes
/// nothing. `--ignore-submodules=untracked`, so a submodule counts
/// where its commit or its tracked files differ, whatever the configuration says, and an untracked
/// file inside it does not.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs: the question belongs to no commit, and under
///   the variable git would answer of another index, per `design@git@index-file-variable-kept`;
/// - `git status` fails: an `Err` carrying git's reason, as [`Invocation::output`] says.
pub fn worktree_clean(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    refuse_index_file("asking which paths of the worktree are not clean")?;
    let out = git(root)
        .args([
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

/// The paths of the index entries of the worktree `root` lies in that `git status` does not
/// report, whatever their file holds: each entry marked assume-unchanged or skip-worktree, over the
/// whole worktree, spelled from its top, whatever directory of it `root` is. `worktree_clean`
/// answers none of them, so a question of whether the worktree holds only what HEAD holds asks
/// both, each one part of it.
///
/// It reads `git ls-files -v -z` at the worktree's top, with no pathspec, so a pathspec variable
/// of the caller empties nothing: an entry tagged in lower case, assume-unchanged, `s` where it
/// carries both marks, or `S`, skip-worktree, is listed; `H` and an unmerged entry's `M` are not,
/// measured with git 2.53.0, over a plain index and a split one.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs: the marks are read from the index, and the
///   question belongs to no commit, per `design@git@index-file-variable-kept`;
/// - `root` lies in no work tree: an `Err` saying so;
/// - `git rev-parse` or `git ls-files` fails: an `Err` carrying git's reason, as
///   [`Invocation::output`] says;
/// - `git ls-files` prints an entry with no tag: an `Err` of the library naming the entry.
pub fn hidden_index_entries(root: &Path) -> io::Result<Vec<Vec<u8>>> {
    refuse_index_file("asking which index entries git status does not report")?;
    let top = top_level(root)?.ok_or_else(|| {
        io::Error::other(format!(
            "`{}` lies in no work tree, so no index entry of it can be hidden",
            root.display()
        ))
    })?;
    let out = git(&top).args(["ls-files", "-v", "-z"]).output()?;
    hidden_paths(&out)
}

/// The paths of the entries of `git ls-files -v -z` whose tag marks them assume-unchanged, a tag
/// in lower case, or skip-worktree, `S`.
fn hidden_paths(out: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    Ok(crate::snapshot::tagged_entries(out)?
        .into_iter()
        .filter(|(tag, _)| tag.is_ascii_lowercase() || *tag == b'S')
        .map(|(_, path)| path.to_vec())
        .collect())
}

/// Each untracked entry under `root`, ignored or not, as git spells it from `root`, in git's order,
/// so the whole worktree's entries, spelled from its top, where `root` is that top: a file by its path, and a directory that holds no tracked file by
/// its path and a closing `/`, whose files are not listed: `git ls-files -z --others --directory`,
/// which reads no ignore rule. A directory of build output is one entry, so the question does not
/// walk it.
///
/// # Errors
///
/// - `GIT_INDEX_FILE` is set, before anything runs: what is untracked is read against the index,
///   and the question belongs to no commit, per `design@git@index-file-variable-kept`;
/// - `git ls-files` fails: an `Err` carrying git's reason, as [`Invocation::output`] says.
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

/// The paths of the output of `git status --porcelain -z`: each entry is two status letters, a
/// space and a path, and an entry whose index letter or worktree letter is `R` or `C` is followed by
/// the path it was renamed or copied from, which is skipped, since the entry's own path names it: a
/// rename in the worktree, of a path added with `git add -N`, sets the worktree letter.
///
/// # Errors
///
/// An entry shorter than its status, which git never prints.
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

/// A version of git, its first three numbers, compared in that order.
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

/// The version of the line `git --version` prints, `git version 2.53.0` and its packagers' forms,
/// such as `git version 2.39.5 (Apple Git-154)` and `git version 2.45.1.windows.1`: the first two
/// numbers after `git version `, and the third where the next part is one. `None` for a line of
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
    // A packager's suffix sits where the third number is absent: `2.45.windows.1` has none.
    let patch = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    Some(GitVersion {
        major,
        minor,
        patch,
    })
}

/// The version of the git that serves the repository `root` lies in, as `git --version` prints it.
///
/// # Errors
///
/// git cannot start or fails, as [`Invocation::output`] says, or it prints a line
/// [`GitVersion`] cannot be read from: an `Err` naming the line.
pub fn version(root: &Path) -> io::Result<GitVersion> {
    let out = git(root).args(["--version"]).output()?;
    let line = String::from_utf8_lossy(&out);
    parse_version(&line).ok_or_else(|| {
        io::Error::other(format!(
            "`git --version` printed `{}`, which names no version",
            line.trim()
        ))
    })
}

/// Create a repository on the unborn branch `main` in the existing directory `dir`.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git init` cannot start or fails, as
/// [`Invocation::output`] says.
pub fn init_repository(dir: &Path) -> io::Result<()> {
    git(dir)
        .args(["init", "-q", "--initial-branch=main"])
        .output()
        .map(|_| ())
}

/// The full object name of the one commit `revision` names, any revision git reads as one object,
/// `:/<text>` and a tag included. A revision that starts with `-` is read as a revision, never as
/// an option. Needs `git` 2.30 or newer, which reads `--end-of-options` in `rev-parse`.
///
/// # Errors
///
/// A range, a revision naming no object, and one whose object is no commit, such as a tree, are
/// an `Err` carrying git's reason, per `design@git@failed-git-is-an-error`; so is any other failure
/// of `git rev-parse`, as [`Invocation::output`] says.
pub fn commit_of(root: &Path, revision: &str) -> io::Result<String> {
    // Resolved bare first, then peeled: a peel written after the caller's revision would join a
    // `:/<text>` search, whose pattern runs to the end of the revision. `--verify` refuses a range
    // and a name of nothing; the peel of the full object name refuses an object that is no commit.
    let ask = |revision: &str| -> io::Result<String> {
        let out = git(root)
            .args(["rev-parse", "--verify", "--end-of-options", revision])
            .output()?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    };
    let object = ask(revision)?;
    ask(&format!("{object}^{{commit}}"))
}

/// A revision resolved once, by [`resolve_revision`]: the commit it names and the full name of the
/// ref it names, read from one run of git.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    /// The commit the revision names, a tag peeled to it.
    pub commit: ObjectId,
    /// The full name of the ref the revision names, such as `refs/remotes/origin/main` for
    /// `origin/main` and the branch HEAD is on for `HEAD`, a symbolic ref followed to the end of
    /// its chain; `None` where it names an object and no ref, such as a hex object name, `HEAD~1`
    /// or a detached HEAD, where it names a pseudo-ref outside `refs/`, such as `ORIG_HEAD`, and
    /// where it names more than one ref, which git reports on stderr.
    pub ref_name: Option<String>,
}

/// Resolve `revision` once, to the commit it names and the full name of the ref it names, so a
/// caller that needs both never hands git the revision a second time, and a ref moved between two
/// readings cannot give it the commit of one state and the name of another.
///
/// One run of `git rev-parse <revision> --symbolic-full-name <revision> --` gives the object and
/// the name, then the object, a full object name, is peeled to its commit. A revision that starts
/// with `-` is refused before git runs, since the first mention stands before any option and would
/// be read as one: a ref whose short name starts with `-` is named by its full name.
///
/// # Errors
///
/// A revision that starts with `-` or is empty, before git runs; a revision naming no object, a
/// range, and one whose object is no commit, such as a tree, each an `Err` carrying git's reason
/// where git gives one, per `design@git@failed-git-is-an-error`; and any other failure of
/// `git rev-parse`, as [`Invocation::output`] says.
pub fn resolve_revision(root: &Path, revision: &str) -> io::Result<Resolved> {
    if revision.is_empty() || revision.starts_with('-') {
        return Err(io::Error::other(format!(
            "`{revision}` is no revision this resolves: a revision does not start with `-` and is \
             not empty; name a ref whose short name starts with `-` by its full name"
        )));
    }
    // `--` after the revisions makes git refuse a word that names no revision rather than read it
    // as a path; git echoes it as the last line.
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
    let peeled = git(root)
        .args([
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{object}^{{commit}}"),
        ])
        .output()?;
    Ok(Resolved {
        commit: printed_id(&peeled, "`git rev-parse`")?,
        ref_name: name,
    })
}

/// The object and the full ref name `git rev-parse <revision> --symbolic-full-name <revision> --`
/// printed in `printed`: one full object name, then at most one name, then `--`. The name is kept
/// where it opens with `refs/`; a pseudo-ref's own name, such as `HEAD` for a detached HEAD, is no
/// ref. `None` for any other shape: a range, which prints a second object opening with `^`, and a
/// revision naming two objects, such as `<merge>^@`, which prints a second full object name,
/// measured with git 2.53.0.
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

/// Where `dir` sits in the worktree it lies in: its path from the worktree's top, as git spells it,
/// with `/` between components and after the last, `git rev-parse --show-prefix`; empty at the
/// top. The same path names the same directory in every worktree of the repository.
///
/// # Errors
///
/// A non-UTF-8 prefix, `dir` in no worktree, or any other failure of `git rev-parse`: an `Err` carrying git's reason,
/// as [`Invocation::output`] says.
pub fn worktree_prefix(dir: &Path) -> io::Result<String> {
    let out = git(dir).args(["rev-parse", "--show-prefix"]).output()?;
    let bytes = out.strip_suffix(b"\n").unwrap_or(&out);
    String::from_utf8(bytes.to_vec()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Where `root` sits in the repository's main working tree, when `root` lies in a linked worktree:
/// the same path relative to the main working tree's top, or `None` in the main working tree, in a
/// repository whose common directory is not a `.git` directory, or where git cannot say.
pub fn main_worktree_path(root: &Path) -> Option<PathBuf> {
    let ask = |what: &str| {
        let out = git(root)
            .args(["rev-parse", "--path-format=absolute", what])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out).trim().to_string();
        (!text.is_empty()).then(|| PathBuf::from(text))
    };
    let top = ask("--show-toplevel")?;
    let common = ask("--git-common-dir")?;
    if common.file_name()? != ".git" {
        return None;
    }
    let main = common.parent()?;
    if main == top {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let top = top.canonicalize().ok()?;
    Some(main.join(root.strip_prefix(&top).ok()?))
}

/// What one revision expression resolves to, or `None` when it names nothing.
///
/// A missing revision is an answer rather than a failure here: the caller asks whether HEAD is
/// in a range and whether a commit has a first parent, and a root commit having none is
/// ordinary. Every other git failure answers `None` too, which its contract does not intend, per
/// `issue@git@rev-parse-answers-none-for-every-git-failure`.
pub fn rev_parse(root: &Path, expression: &str) -> Option<String> {
    let out = git(root)
        .args(["rev-parse", "--verify", "--quiet", expression])
        .accept(1)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out).trim().to_string();
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, isolated_repository, scratch_repository, write};

    /// The claim: each entry gives its path, a rename's original path is skipped, whether the
    /// index or the worktree renamed it, an untracked path is given, and an entry with no status is
    /// an error. Mutations checked: the skip of the original path removed; caught; the worktree
    /// letter's test, `|| matches!(y, b'R' | b'C')`, removed; caught.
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

    /// The claim (C12, the question): a clean worktree answers no path; a modified file, a staged
    /// one and an untracked file each answer their own path, an untracked file inside a new
    /// directory itself; an ignored file answers nothing.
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

    /// The claim: an entry tagged in lower case, `s` for both marks among them, or `S` is hidden,
    /// `H` and `M` are not, and an entry with no tag is an error. Mutations checked: `|| *tag ==
    /// b'S'` removed, in `hidden_paths`; and, in `tagged_entries` of `snapshot`, the space after
    /// the tag no longer required, which reads `H` alone as an entry; and the space after the tag
    /// matched as any byte, `[tag, b' ', path @ ..]` made `[tag, _, path @ ..]`, which reads an
    /// entry with no space after its tag; each caught.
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

    /// The claim: in a repository, an entry marked assume-unchanged and one marked skip-worktree
    /// are hidden, each with an edit `worktree_clean` does not report, and a plain entry is not.
    /// The second half is a measurement of git's `status`, with git 2.53.0, which no mutation of
    /// this crate reaches; the first half is caught by the mutations of
    /// `the_hidden_paths_are_the_assume_unchanged_and_the_skip_worktree`.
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

    /// The claim: asked from a directory below the worktree's top, the hidden entries are those of
    /// the whole worktree, spelled from its top, an entry carrying both marks among them.
    /// Mutation checked, in `hidden_index_entries`: `git(&top)` replaced by `git(root)`, which
    /// lists the directory's subtree alone, spelled from it; caught.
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
        // Two commands, one per mark: with git 2.53.0, one `git update-index --assume-unchanged
        // --skip-worktree both.md` sets one mark only, `git ls-files -v` then tagging it `h`, so
        // the entry would not carry the two marks whose tag `s` this case reads.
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

    /// The claim: the untracked entries are each untracked file, ignored or not, and each
    /// untracked directory as one entry closed by `/`, its files unlisted; a tracked file is none.
    /// Mutation checked, in `untracked_entries`: `"--directory"` removed, which lists each file of
    /// the ignored directory; caught.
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

    /// The claim (C2, the parse): the version is the first three numbers of the line, the third
    /// 0 where a packager's suffix takes its place, compared number by number; a line of another
    /// shape names none. Mutation checked: `.unwrap_or(0)` made `.unwrap_or(9)`; caught.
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

    /// The claim: a directory's path from its worktree's top is empty at the top and ends with `/`
    /// below it, as git spells it. Mutation checked, in `worktree_prefix`: `"--show-prefix"` made
    /// `"--show-cdup"`, which answers the way up; caught.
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
        // The macOS runner refuses the name itself with EILSEQ, under
        // `design@knowledge-architect@platform-skips`. On Linux the case
        // catches lossy decoding. Byte support is still outstanding in
        // `issue@git@the-worktree-prefix-is-decoded`.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            let name = std::ffi::OsStr::from_bytes(b"p\xff");
            std::fs::create_dir(repo.join(name)).unwrap();
            assert!(worktree_prefix(&repo.join(name)).is_err());
        }
    }

    /// The claim: in the main working tree there is no other checkout to point at, so the answer
    /// is `None`, in its top and in a directory below it, and never the directory itself.
    #[test]
    fn the_main_working_tree_has_no_main_worktree_path() {
        let scratch = tempfile::TempDir::with_prefix("klarch-git-main-worktree-")
            .expect("a scratch directory");
        let dir = scratch.path();
        std::fs::create_dir_all(dir.join("sub")).expect("a temporary directory");
        init_repository(dir).expect("git init");
        assert_eq!(main_worktree_path(dir), None);
        assert_eq!(main_worktree_path(&dir.join("sub")), None);
    }

    /// The claim: `commit_of` gives the commit a revision names, `:/<text>` included, and refuses
    /// with git's reason a range, a name of nothing, a tree, and a revision that starts with `-`,
    /// which it reads as a revision rather than as an option. Mutations checked, in `commit_of`:
    /// `"--end-of-options"` removed, which reads `-q` as the option and refuses it with no reason
    /// but its exit status; the peel `ask(&format!("{object}^{{commit}}"))` made `Ok(object)`,
    /// which gives a tree; and the two asks made one, `ask(&format!("{revision}^{{commit}}"))`,
    /// whose peel joins the `:/<text>` search; each caught.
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
        assert_eq!(head.len(), 40, "{head}");
        assert_eq!(commit_of(repo, ":/the first").expect("a search"), head);
        for refused in ["HEAD..HEAD", "nowhere-at-all", "HEAD^{tree}", "-q"] {
            let e = commit_of(repo, refused).expect_err(refused).to_string();
            assert!(e.contains("Needed a single revision"), "{refused}: {e}");
        }
    }
    /// The claim: `resolve_revision` gives, from one run, the commit a revision names, a tag
    /// peeled, and the full name of the ref it names, or none for an object that is no ref, a
    /// detached HEAD and an expression; it refuses a range, a range of two object names, which
    /// names no ref at its right end, a revision naming two commits, a name of nothing and a tree
    /// with git's reason, and a revision that starts with `-` before git runs. Mutations checked,
    /// in `resolved_lines`: `name.starts_with("refs/").then(|| (*name).to_string())` made
    /// `Some((*name).to_string())`, which names `HEAD` as a ref; the arm `[] => Some((object,
    /// None)),` removed, which refuses a revision that names no ref; the guard
    /// `!name.starts_with('^') && ObjectId::from_hex(name).is_none()` made
    /// `ObjectId::from_hex(name).is_none()`, which resolves `<hex>..<hex>` to its right end, and
    /// made `!name.starts_with('^')`, which resolves `<merge>^@` to its first parent; in
    /// `resolve_revision`, the peel made `Ok(Resolved { commit: object, ref_name: name })`, which
    /// gives the tag's object; and `revision.is_empty() || revision.starts_with('-')` made
    /// `revision.is_empty()`, which hands `-q` to git; each caught.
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
        let id =
            |r: &str| ObjectId::from_hex(&commit_of(repo, r).expect("a commit")).expect("an id");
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

    /// The claim: the top level of the work tree a directory lies in is answered from a
    /// subdirectory, and `None` outside every repository and in a bare one, where
    /// `--show-toplevel` fails. Mutation checked, in `top_level`: the `inside_work_tree` question
    /// removed, which fails in a bare repository; caught.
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
    }

    /// The claim: the top of a work tree whose path holds a byte no UTF-8 decoding accepts is that
    /// path, byte for byte, so git can start in it, per `design@git@a-path-is-bytes`. Windows and
    /// macOS refuse the name, per `design@knowledge-architect@platform-skips`. Mutation checked, in
    /// `top_level`: the path decoded first, `out.strip_suffix(b"\n").unwrap_or(&out),` made
    /// `String::from_utf8_lossy(out.strip_suffix(b"\n").unwrap_or(&out)).as_bytes(),`; caught.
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

    /// The claim: a clone cut by `--depth` is shallow, and the repository it was cloned from is
    /// not. Mutation checked, in `is_shallow`: `"true" => Ok(true)` made `"true" => Ok(false)`;
    /// caught.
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
