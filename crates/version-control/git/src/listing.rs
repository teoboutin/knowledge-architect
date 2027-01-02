//! Lists what a project holds, and asks git's ignore rules about a path.
//!
//! The functions that ask about ignoring differ in what they count:
//!
//! | Function | Tracked paths | Rules |
//! | --- | --- | --- |
//! | [`ignores`] and [`ignored`] | Never ignored | All of this clone, without the user's own ignore file |
//! | [`ignored_by_exact_case`] | Never ignored | The same, with exact letter case |
//! | [`tracked_and_ignored`] | Those alone | The same, with exact letter case |
//! | [`gitignore_files_cover`] and [`covered_by_gitignore_files`] | Judged by their name | Only the `.gitignore` files, with exact letter case |
//! | [`anchored_ignore_rule`] | Judged by their name | As [`gitignore_files_cover`], and the `.gitignore` in `root` must hold the rule itself |
//!
//! The first two follow `core.ignorecase` of the clone. `design@git@ignore-rules-by-exact-case` says
//! which to use for what.

use crate::invocation::{as_path, git, named, nul_separated, nul_strings};
use crate::objects::ObjectId;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// Whether git ignores `path`, relative to `root`, in this clone. The answer is `false` for a
/// tracked path, whatever the rules say.
///
/// # Errors
///
/// Git fails, as outside every repository. The error carries its reason, as
/// [`Invocation::output`](crate::invocation::Invocation::output) says.
pub fn ignores(root: &Path, path: &str) -> io::Result<bool> {
    git(root)
        .args(["check-ignore", "-q", "--", path])
        .accept(1)
        .code()
        .map(|code| code == 0)
}

/// Whether the `.gitignore` files cover `path`, relative to `root`. Write a directory with its
/// slash at the end.
///
/// The answer is the one that every clone with these files gives, unlike that of [`ignores`]. A
/// tracked path is judged by its name like any other. The clone's own `.git/info/exclude` does not
/// count. Letter case matters, also where the clone is configured to fold it. The files are read
/// from the disk, so one that git does not track counts.
///
/// # Errors
///
/// Git fails, with its reason, or its answer has another form than documented (`InvalidData`).
pub fn gitignore_files_cover(root: &Path, path: &str) -> io::Result<bool> {
    Ok(!covered_by_gitignore_files(root, &[path.to_string()])?.is_empty())
}

/// Which of `paths` the `.gitignore` files cover, each judged as [`gitignore_files_cover`] does.
///
/// One git process answers for all. Without a path, none is started.
///
/// # Errors
///
/// As [`gitignore_files_cover`]. One path that git refuses, such as one beyond a symlink, fails the
/// whole question.
///
/// # Panics
///
/// As [`ignored`].
pub fn covered_by_gitignore_files(root: &Path, paths: &[String]) -> io::Result<HashSet<String>> {
    let mut covered = HashSet::new();
    if paths.is_empty() {
        return Ok(covered);
    }
    let out = ignore_records(root, paths)?;
    for (path, (source, pattern)) in paths.iter().zip(ignore_fields(&out, paths.len())?) {
        if is_gitignore_rule(source, pattern) {
            covered.insert(path.clone());
        }
    }
    Ok(covered)
}

/// Whether a `!` rule in the ignore file `nested` decides about `path`. A rule added to an ignore
/// file further up could then not cover the path.
///
/// # Errors
///
/// As [`gitignore_files_cover`].
pub fn nested_negation(root: &Path, path: &str, nested: &str) -> io::Result<bool> {
    let out = ignore_records(root, &[path.to_string()])?;
    Ok(ignore_fields(&out, 1)?.iter().any(|(source, pattern)| {
        pattern.starts_with(b"!")
            && (*source == nested.as_bytes() || source.ends_with(format!("/{nested}").as_bytes()))
    }))
}

fn ignore_records(root: &Path, paths: &[String]) -> io::Result<Vec<u8>> {
    // `--verbose` names the one rule that decides and its file. A `.gitignore` file outranks the
    // exclude file, so if another file is named, no `.gitignore` matched. Read the record and not
    // the exit code, which is 0 for a `!` rule too. `--no-index` judges a tracked path by the
    // rules, and `--non-matching` prints a record with empty fields where no rule matches.
    git(root)
        .args(["-c", "core.ignorecase=false", "check-ignore"])
        .args(["--no-index", "--stdin", "-z", "--verbose", "--non-matching"])
        .stdin(nul_terminated(paths))
        .accept(1)
        .output()
}

fn nul_terminated<'a>(paths: impl IntoIterator<Item = &'a String>) -> Vec<u8> {
    let mut out = Vec::new();
    for path in paths {
        out.extend_from_slice(path.as_bytes());
        out.push(0);
    }
    out
}

/// Whether the `.gitignore` in `root` itself holds the line `rule`, such as `/cache/`, and the
/// ignore files still cover that directory. A wider rule in a directory above does not count, since
/// the project would lose it in a clone of its own.
///
/// The answer is `false` where the file is missing or is a link.
///
/// # Errors
///
/// `rule` does not have the form `/directory/`, the file cannot be read, or
/// [`gitignore_files_cover`] fails.
pub fn anchored_ignore_rule(root: &Path, rule: &str) -> io::Result<bool> {
    let path = rule
        .strip_prefix('/')
        .filter(|p| p.ends_with('/') && p.len() > 1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected /directory/"))?;
    let file = root.join(".gitignore");
    match file.symlink_metadata() {
        Ok(meta) if !meta.is_file() => return Ok(false),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
        Ok(_) => {}
    }
    let bytes = std::fs::read(file)?;
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let present = bytes
        .split(|b| *b == b'\n')
        .any(|line| line.strip_suffix(b"\r").unwrap_or(line) == rule.as_bytes());
    if !present {
        return Ok(false);
    }
    gitignore_files_cover(root, path)
}

/// Whether a `.gitignore` file decides, with a rule that is not a `!` one.
fn is_gitignore_rule(source: &[u8], pattern: &[u8]) -> bool {
    // Git names a `.gitignore` by its path from the top, and the exclude file by an absolute path
    // when asked from a linked worktree. So only the last segment tells them apart.
    let name = source
        .rsplit(|b| *b == b'/' || *b == b'\\')
        .next()
        .unwrap_or(source);
    name == b".gitignore" && !pattern.starts_with(b"!")
}

/// The source and the pattern of each record, in the order in which the paths were asked.
fn ignore_fields(out: &[u8], asked: usize) -> io::Result<Vec<(&[u8], &[u8])>> {
    let fields: Vec<&[u8]> = out.split(|b| *b == 0).collect();
    let (records, rest) = fields.as_chunks::<4>();
    // A NUL ends every field, so one empty piece follows the last.
    if records.len() != asked || rest != [b""] {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "`git check-ignore --verbose` gave {:?}, not a record of four fields for each of \
                 {asked} paths",
                String::from_utf8_lossy(out)
            ),
        ));
    }
    Ok(records
        .iter()
        .map(|[source, _line, pattern, _path]| (*source, *pattern))
        .collect())
}

/// What an entry of a listing is, by its mode.
///
/// A symlink and a gitlink are not documents. Read from disk, a symlink gives the content of its
/// target. Read from a commit, it gives the target's path. A gitlink names a commit of another
/// repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// Anything else. Mostly a regular file, but also the directory of an untracked nested
    /// repository.
    File,
    /// A symlink, mode `120000`.
    Symlink,
    /// A submodule's gitlink, mode `160000`.
    Gitlink,
}

impl EntryKind {
    /// The kind for `mode`, in six digits. A mode it does not know is a file, as for
    /// [`crate::ObjectKind::of_mode`], which reads the modes of a tree object.
    pub(crate) fn of_mode(mode: &[u8]) -> EntryKind {
        match mode {
            b"120000" => EntryKind::Symlink,
            b"160000" => EntryKind::Gitlink,
            _ => EntryKind::File,
        }
    }
}

/// One entry of a listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The path relative to the directory git was asked from.
    pub rel: PathBuf,
    /// What it is.
    pub kind: EntryKind,
}

/// What git tracks below `root`, and what it neither tracks nor ignores, sorted by path. The second
/// list holds the untracked paths alone. A file that was staged and never committed is tracked.
///
/// The checks read what this lists. An ignore rule cannot take a tracked file out, per
/// `design@model@git-supplies-the-walk`.
///
/// A tracked entry is a symlink if the index says so, also where the checkout could not create one.
/// It is one too if a symlink stands at its path on disk, since someone can replace a tracked file
/// by a symlink without staging it.
///
/// # Errors
///
/// Git fails, as outside every repository. The error carries its reason.
pub fn entries(root: &Path) -> io::Result<(Vec<Entry>, Vec<PathBuf>)> {
    let kind_on_disk = |rel: &Path| match std::fs::symlink_metadata(root.join(rel)) {
        Ok(meta) if meta.file_type().is_symlink() => EntryKind::Symlink,
        _ => EntryKind::File,
    };
    let mut out = staged_entries(root)?;
    for entry in out.iter_mut().filter(|e| e.kind == EntryKind::File) {
        entry.kind = kind_on_disk(&entry.rel);
    }
    // Do not add `core.ignorecase=false` here. On a disk that folds case, Git would then list a
    // tracked `README.md` whose file is named `Readme.md` as untracked too.
    let others = git(root)
        .args(["ls-files", "-z", "--others", "--exclude-standard"])
        .paths()?;
    out.extend(others.iter().map(|rel| Entry {
        rel: rel.clone(),
        kind: kind_on_disk(rel),
    }));
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    // The index holds up to three versions of a path in conflict. Listed for each, a file would be
    // read as several that define the same things.
    out.dedup_by(|a, b| a.rel == b.rel);
    Ok((out, others))
}

/// The entries of the index below `root`. A path in conflict comes once for each of its versions.
fn staged_entries(root: &Path) -> io::Result<Vec<Entry>> {
    let staged = git(root)
        .args(["ls-files", "-z", "-s", "--cached"])
        .output()?;
    Ok(nul_separated(&staged)
        .into_iter()
        .filter_map(mode_and_path)
        .collect())
}

/// Reads one line of `ls-files -s` or `ls-tree -r`. The fields between the mode and the first tab
/// differ between the two. The path can hold a tab itself.
pub(crate) fn mode_and_path(line: &[u8]) -> Option<Entry> {
    let space = line.iter().position(|b| *b == b' ')?;
    let tab = line.iter().position(|b| *b == b'\t')?;
    Some(Entry {
        rel: as_path(&line[tab + 1..]),
        kind: EntryKind::of_mode(&line[..space]),
    })
}

/// Every path in the index, ignored ones and those of `git add -N` included.
///
/// # Errors
///
/// Git cannot list the index.
pub(crate) fn indexed_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    git(root).args(["ls-files", "-z", "--cached"]).paths()
}

/// The first path in the index that is `directory` or lies below it, whatever the case of its ASCII
/// letters, since another system may take both spellings for one directory.
///
/// # Errors
///
/// Git cannot list the index.
pub fn indexed_under(root: &Path, directory: &Path) -> io::Result<Option<PathBuf>> {
    Ok(indexed_paths(root)?.into_iter().find(|p| {
        let mut path = p.components();
        directory.components().all(|part| {
            path.next()
                .is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(part.as_os_str()))
        })
    }))
}

/// Whether `commit` holds a file or a directory at `path`, relative to `root`.
///
/// # Errors
///
/// `commit` names no commit, or git fails, with its reason.
pub fn tracked_at(root: &Path, commit: &ObjectId, path: &str) -> io::Result<bool> {
    git(root)
        .args(["ls-tree", "--name-only", "-z", commit.as_str(), "--", path])
        .output()
        .map(|out| !out.is_empty())
}

/// The files that git tracks although a rule, in the same letter case, ignores them.
///
/// Someone who reads the rule believes that such a file is out of the project, while every listing
/// holds it.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn tracked_and_ignored(root: &Path) -> io::Result<Vec<PathBuf>> {
    git(root)
        .args(["-c", "core.ignorecase=false", "ls-files", "-z"])
        .args(["--cached", "--ignored", "--exclude-standard"])
        .paths()
}

/// A path as [`ignored`] and [`ignored_by_exact_case`] take it and give it back, with `/` between
/// segments on Windows too.
///
/// `claims_dir` says that a directory is meant, and adds a slash at the end. Git matches a rule
/// such as `target/` against a path that is not on disk only if the slash is there. Do not look at
/// the disk instead, since the answer would then differ between a fresh clone and a built one.
///
/// A name that is not UTF-8 is changed, per `issue@git@non-utf-8-and-backslash-names-get-a-wrong-answer`.
pub fn ignore_query(target: &Path, claims_dir: bool) -> String {
    let mut out = named(target);
    if claims_dir && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// Which of `queries`, spelled by [`ignore_query`], git ignores in this clone. A tracked path is
/// never among them. Where the clone folds letter case, a rule in another case counts.
///
/// A query names a path and never a pattern of git's own, whatever it begins with. One that leads
/// through a symlink gets the answer about the link. One that leads into a submodule is not
/// ignored.
///
/// One git process answers for all, and two more run where a query leads through a link. Without a
/// query that has text, none is started.
///
/// # Errors
///
/// Git fails, with its reason, as over a path outside the repository.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn ignored(root: &Path, queries: &[String]) -> io::Result<HashSet<String>> {
    batch_ignored(root, &[], queries)
}

/// As [`ignored`], but a rule counts only in its own letter case. Use it for a verdict on the
/// project, which must not depend on the machine.
///
/// # Errors
///
/// Git fails, with its reason.
///
/// # Panics
///
/// As [`ignored`].
pub fn ignored_by_exact_case(root: &Path, queries: &[String]) -> io::Result<HashSet<String>> {
    batch_ignored(root, &["-c", "core.ignorecase=false"], queries)
}

fn batch_ignored(root: &Path, options: &[&str], queries: &[String]) -> io::Result<HashSet<String>> {
    let wanted: Vec<&str> = queries
        .iter()
        .map(String::as_str)
        .filter(|q| !q.is_empty())
        .collect();
    if wanted.is_empty() {
        return Ok(HashSet::new());
    }
    let ask = |paths: &[&str]| -> io::Result<HashSet<String>> {
        // Git reads the magic of a pathspec only at its beginning. Without the `./`, it would
        // refuse `:!a.md`, and look for `:/a.md` at the top of the repository.
        let spelled: Vec<String> = paths.iter().map(|path| format!("./{path}")).collect();
        let out = git(root)
            .args(options)
            .args(["check-ignore", "-z", "--stdin"])
            // Exit code 1 means that nothing matched, as in most projects.
            .accept(1)
            .stdin(nul_terminated(&spelled))
            .output()?;
        Ok(nul_strings(&out)
            .into_iter()
            .map(|path| path.strip_prefix("./").unwrap_or(&path).to_string())
            .collect())
    };
    let refused = match ask(&wanted) {
        Ok(ignored) => return Ok(ignored),
        Err(refused) => refused,
    };
    // Git fails the whole batch over one path that leads through a symlink or into a submodule. We
    // look for these only now, since few projects have any.
    let submodules: HashSet<String> = staged_entries(root)?
        .into_iter()
        .filter(|entry| entry.kind == EntryKind::Gitlink)
        .map(|entry| named(&entry.rel))
        .collect();
    let cut: Vec<&str> = wanted
        .iter()
        .map(|query| up_to_link(root, &submodules, query))
        .collect();
    if cut == wanted {
        return Err(refused);
    }
    let ignored = ask(&cut)?;
    Ok(wanted
        .iter()
        .zip(cut)
        .filter(|(_, asked)| ignored.contains(*asked))
        .map(|(query, _)| (*query).to_string())
        .collect())
}

/// `query` up to the first symlink on disk or submodule that it leads through, or else all of it. A
/// slash after a link leads through it too.
fn up_to_link<'a>(root: &Path, submodules: &HashSet<String>, query: &'a str) -> &'a str {
    query
        .match_indices('/')
        .map(|(at, _)| &query[..at])
        .find(|above| submodules.contains(*above) || root.join(above).is_symlink())
        .unwrap_or(query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{scratch_repository, write};

    /// The rule in the outer repository covers the directory too, and must not count. A `!` rule
    /// after ours uncovers it again.
    #[test]
    fn anchored_ignore_needs_both_local_text_and_coverage() {
        let scratch = scratch_repository("anchored");
        let root = scratch.path();
        let inner = root.join("inner");
        let covers = || anchored_ignore_rule(&inner, "/cache/").unwrap();
        write(root, ".gitignore", "cache/\n");
        write(root, "inner/.gitignore", "cache/\n");
        assert!(!covers());
        write(root, "inner/.gitignore", "/cache/\n!/cache/\n");
        assert!(!covers());
        write(root, "inner/.gitignore", "/cache/\r\n");
        assert!(covers());
    }

    #[test]
    fn a_directory_claim_is_asked_with_the_trailing_slash_and_a_file_claim_without() {
        // A path in a fresh clone is not on disk, so git can tell a directory only by the slash.
        assert_eq!(ignore_query(Path::new("target"), true), "target/");
        assert_eq!(ignore_query(Path::new("target"), false), "target");
        assert_eq!(ignore_query(Path::new("a/b.txt"), false), "a/b.txt");
        assert_eq!(ignore_query(Path::new("a/b/"), true), "a/b/");
    }

    #[test]
    fn an_empty_batch_asks_git_nothing_and_answers_nothing() {
        // The directory does not exist, so starting git there would fail.
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-empty-").expect("a scratch directory");
        let dir = scratch.path().join("absent");
        assert_eq!(
            ignored(&dir, &[]).expect("no process, no failure"),
            HashSet::new()
        );
        assert_eq!(
            ignored(&dir, &[String::new()]).expect("an empty spelling asks nothing"),
            HashSet::new()
        );
    }

    /// A citation can name any path. Git reads some of these as a pattern of its own, and refuses
    /// the whole batch over others.
    #[test]
    fn a_path_git_would_refuse_or_misread_is_answered_and_the_others_with_it() {
        let scratch = scratch_repository("odd-paths");
        let repo = scratch.path();
        write(repo, ".gitignore", "/gen.md\n/in/top.md\n:!odd.md\n");
        let root = repo.join("in");
        write(&root, "plain.md", "# Plain\n");
        write(&root, "sub/inner.md", "# Inner\n");
        let sub = root.join("sub");
        for args in [
            &["init", "-q"][..],
            &["add", "-A"],
            &[
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@example.org",
                "commit",
                "-qm",
                "a",
            ],
        ] {
            git(&sub).args(args).output().expect("the inner repository");
        }
        git(repo)
            .args(["add", "in/sub"])
            .output()
            .expect("a gitlink");
        let asked = [
            "top.md",
            ":!x.md",
            ":!odd.md",
            ":/gen.md",
            ":(top)gen.md",
            "sub",
            "sub/",
            "sub/top.md",
            "plain.md",
        ]
        .map(String::from);
        assert_eq!(
            ignored(&root, &asked).unwrap(),
            HashSet::from(["top.md", ":!odd.md"].map(String::from))
        );
    }

    #[test]
    fn a_listing_line_is_classified_by_its_mode_in_both_formats() {
        // The two formats have different fields between the mode and the first tab.
        let staged =
            mode_and_path(b"120000 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391 0\tdocs/link.md")
                .expect("an entry");
        assert_eq!(staged.kind, EntryKind::Symlink);
        assert_eq!(staged.rel, PathBuf::from("docs/link.md"));
        let tree =
            mode_and_path(b"160000 commit e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\tvendor/sub")
                .expect("an entry");
        assert_eq!(tree.kind, EntryKind::Gitlink);
        assert_eq!(tree.rel, PathBuf::from("vendor/sub"));
        let file = mode_and_path(b"100644 blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\ta\tb.md")
            .expect("an entry");
        assert_eq!(file.kind, EntryKind::File);
        assert_eq!(
            file.rel,
            PathBuf::from("a\tb.md"),
            "the path may hold a tab"
        );
        assert!(mode_and_path(b"no tab here").is_none());
    }

    /// Another clone must get the same answer, so the exclude file never counts, even where
    /// `ignores` says yes because of it.
    #[test]
    fn the_gitignore_files_alone_cover_a_path() {
        let scratch = scratch_repository("gitignore-files");
        let repo = scratch.path();
        let exclude = repo.join(".git/info/exclude");
        let covers = |dir: &Path| gitignore_files_cover(dir, "CLAUDE.local.md").expect("an answer");
        assert!(!covers(repo), "no rule");
        write(repo, ".gitignore", "CLAUDE.local.md\n");
        assert!(covers(repo), "a line of the root's .gitignore");
        write(repo, ".gitignore", "CLAUDE.local.md\n!CLAUDE.local.md\n");
        assert!(!covers(repo), "a negation the file ends on");
        write(repo, ".gitignore", "");
        std::fs::write(&exclude, "CLAUDE.local.md\n").expect("the exclude file");
        assert!(ignores(repo, "CLAUDE.local.md").expect("an answer"));
        assert!(!covers(repo), "a line of the exclude file alone");
        write(repo, ".gitignore", "!CLAUDE.local.md\n");
        assert!(!covers(repo), "a negation over the exclude file's line");
        std::fs::write(&exclude, "").expect("the exclude file");
        write(repo, ".gitignore", "");
        write(repo, "inner/.gitignore", "CLAUDE.local.md\n");
        assert!(
            covers(&repo.join("inner")),
            "the nested directory's .gitignore"
        );
        assert!(
            !covers(repo),
            "a deeper .gitignore covers nothing at the root"
        );
    }

    #[test]
    /// `ignores` says no for a tracked path. The question whether a rule covers it needs the other
    /// function.
    fn a_tracked_path_is_answered_by_the_rules() {
        let scratch = scratch_repository("gitignore-tracked");
        let repo = scratch.path();
        write(repo, ".gitignore", "CLAUDE.local.md\n");
        write(repo, "CLAUDE.local.md", "# Local\n");
        git(repo)
            .args(["add", "-f", "CLAUDE.local.md"])
            .output()
            .expect("staged");
        assert_eq!(
            indexed_under(repo, Path::new("claude.local.md")).unwrap(),
            Some(PathBuf::from("CLAUDE.local.md"))
        );
        assert!(indexed_under(repo, Path::new("CLAUDE")).unwrap().is_none());
        assert!(!ignores(repo, "CLAUDE.local.md").expect("an answer"));
        assert!(gitignore_files_cover(repo, "CLAUDE.local.md").expect("an answer"));
        assert_eq!(
            indexed_paths(repo).unwrap(),
            [PathBuf::from("CLAUDE.local.md")]
        );
    }

    /// Other machines may not fold case as this clone is told to.
    #[test]
    fn a_rule_matches_in_its_own_case_whatever_the_clone_declares() {
        let scratch = scratch_repository("gitignore-case");
        let repo = scratch.path();
        git(repo)
            .args(["config", "core.ignorecase", "true"])
            .output()
            .expect("configured");
        write(repo, ".gitignore", "claude.local.md\n");
        assert!(ignores(repo, "CLAUDE.local.md").expect("an answer"));
        assert!(!gitignore_files_cover(repo, "CLAUDE.local.md").expect("an answer"));
        let asked = ["CLAUDE.local.md", "claude.local.md"].map(String::from);
        assert_eq!(ignored(repo, &asked).unwrap().len(), 2);
        assert_eq!(
            ignored_by_exact_case(repo, &asked).unwrap(),
            HashSet::from(["claude.local.md".to_string()])
        );
        write(repo, "CLAUDE.local.md", "# Local\n");
        git(repo)
            .args(["add", "-f", "CLAUDE.local.md"])
            .output()
            .expect("staged");
        assert!(tracked_and_ignored(repo).unwrap().is_empty());
    }

    /// Someone renames `README.md` to `Readme.md` on a disk that folds case. Listed under both
    /// names, everything in the file would be defined twice.
    #[test]
    fn a_tracked_file_renamed_in_case_alone_is_not_untracked_where_case_folds() {
        let scratch = scratch_repository("renamed-case");
        let repo = scratch.path();
        git(repo)
            .args(["config", "core.ignorecase", "true"])
            .output()
            .expect("configured");
        write(repo, "README.md", "# Readme\n");
        git(repo)
            .args(["add", "README.md"])
            .output()
            .expect("staged");
        std::fs::rename(repo.join("README.md"), repo.join("Readme.md")).expect("renamed");
        assert!(entries(repo).unwrap().1.is_empty());
    }

    /// The absolute path is what git prints from a linked worktree. The pattern `\!CLAUDE.local.md`
    /// is no negation, since it covers a file whose name begins with `!`.
    #[test]
    fn a_record_is_read_by_the_name_of_its_source() {
        let record = |source: &str, pattern: &str| {
            format!("{source}\x001\x00{pattern}\x00CLAUDE.local.md\x00").into_bytes()
        };
        let read = |r: &[u8]| {
            let (source, pattern) = ignore_fields(r, 1).expect("a record")[0];
            is_gitignore_rule(source, pattern)
        };
        assert!(!read(&record(
            "/home/u/r/.git/info/exclude",
            "CLAUDE.local.md"
        )));
        assert!(read(&record("sub/.gitignore", "CLAUDE.local.md")));
        assert!(read(&record(r"C:\r\sub\.gitignore", "CLAUDE.local.md")));
        assert!(!read(&record(".gitignore", "!CLAUDE.local.md")));
        assert!(read(&record(".gitignore", r"\!CLAUDE.local.md")));
        assert!(!read(b"\0\0\0CLAUDE.local.md\0"));
        assert!(ignore_fields(b"", 1).is_err());
        assert!(ignore_fields(b".gitignore\x001\x00x\x00a\x00b\x00", 1).is_err());
    }

    /// Each path has to get its own answer, also beside one that no rule matches.
    #[test]
    fn a_batch_names_the_paths_that_the_gitignore_files_cover() {
        let scratch = scratch_repository("gitignore-batch");
        let repo = scratch.path();
        write(repo, ".gitignore", "*.log\n!keep.log\n/target/\n");
        let asked = ["free.md", "a.log", "keep.log", "target/"].map(String::from);
        assert_eq!(
            covered_by_gitignore_files(repo, &asked).unwrap(),
            HashSet::from(["a.log", "target/"].map(String::from))
        );
    }
}
