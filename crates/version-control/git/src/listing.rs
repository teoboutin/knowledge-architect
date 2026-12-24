//! The listing a walk reads, and the ignore rules a path is asked against.

#[cfg(doc)]
use crate::invocation::Invocation;
use crate::invocation::{as_path, git, named, nul_separated, nul_strings};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

/// Whether git ignores `path`, relative to `root`, by the rules of the repository `root` lies in.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git check-ignore` fails, as outside every repository, as
/// [`Invocation::output`] says. Its exit 1, the path is not ignored, is the answer `false`.
pub fn ignores(root: &Path, path: &str) -> io::Result<bool> {
    git(root)
        .args(["check-ignore", "-q", "--", path])
        .accept(1)
        .code()
        .map(|code| code == 0)
}

/// Whether the `.gitignore` files of the repository `root` lies in cover `path`, relative to
/// `root`, a directory spelled with its trailing slash: the answer of the rules a commit can hold,
/// the same on every clone and on every disk.
///
/// Unlike [`ignores`], the answer turns on nothing but those files and the path's spelling: a path
/// the index holds is answered as one it does not; a rule of the clone's own exclude file,
/// `.git/info/exclude`, covers nothing, and neither does the per-user excludes file, pinned away
/// for every invocation; and a rule matches in the case it is written in, whatever case folding
/// the clone's configuration declares for its disk. A negation that a `.gitignore` file ends
/// on uncovers the path, as git reads it. The files are read from the disk, so a `.gitignore`
/// git does not track counts too.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git check-ignore` fails, as outside every repository, as
/// [`Invocation::output`] says, and an `Err` of kind `InvalidData` where its answer is not the one
/// record its documentation describes.
pub fn gitignore_files_cover(root: &Path, path: &str) -> io::Result<bool> {
    covered_by_a_gitignore_file(&ignore_record(root, path)?)
}

/// Whether a negation in the named nested ignore file decides this path.
/// Appending a positive rule to a parent cannot override such a decision.
///
/// # Errors
///
/// Returns Git's error or a malformed response as in [`gitignore_files_cover`].
pub fn nested_negation(root: &Path, path: &str, nested: &str) -> io::Result<bool> {
    let record = ignore_record(root, path)?;
    let (source, pattern) = ignore_fields(&record)?;
    Ok(pattern.starts_with(b"!")
        && (source == nested.as_bytes() || source.ends_with(format!("/{nested}").as_bytes())))
}

fn ignore_record(root: &Path, path: &str) -> io::Result<Vec<u8>> {
    let mut input = path.as_bytes().to_vec();
    input.push(0);
    // `--verbose` names the source and the pattern of the rule that decides, which is the
    // last match of the source git ranks first: a `.gitignore` file outranks the exclude file, so
    // where that source is no `.gitignore`, no `.gitignore` matched. Its exit code is 0 for a
    // negation that decides too, so the record is read, never the code; `--non-matching` gives
    // a record with empty fields where no rule matches, and `-z` takes `--stdin`. `--no-index`
    // asks the rules about a path the index holds, which `check-ignore` otherwise answers as not
    // ignored, and `core.ignorecase=false` matches a rule in its own case, which a clone on a
    // case-folding disk is configured otherwise to ignore.
    let out = git(root)
        .args(["-c", "core.ignorecase=false", "check-ignore"])
        .args(["--no-index", "--stdin", "-z", "--verbose", "--non-matching"])
        .stdin(input)
        .accept(1)
        .output()?;
    Ok(out)
}

/// Whether the local `.gitignore` contains the exact anchored directory rule
/// and the ignore files still cover its path. A broader ancestor rule alone
/// cannot stand in for a rule the project needs to carry into a fresh clone.
///
/// # Errors
///
/// An invalid rule, a file that cannot be read, or a failure of
/// [`gitignore_files_cover`]. A missing file or a redirected file cannot supply
/// the rule.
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

/// Whether one record of `git check-ignore -z --verbose --non-matching`,
/// `<source> NUL <linenum> NUL <pattern> NUL <pathname> NUL`, names a `.gitignore` file as the
/// source of a pattern that is not a negation.
fn covered_by_a_gitignore_file(record: &[u8]) -> io::Result<bool> {
    let (source, pattern) = ignore_fields(record)?;
    // git names the exclude file relative to the repository's root, or by an absolute path from a
    // linked worktree, and a `.gitignore` file by its path from the root: the name after the last
    // separator tells them apart.
    let name = source
        .rsplit(|b| *b == b'/' || *b == b'\\')
        .next()
        .unwrap_or(source);
    Ok(name == b".gitignore" && !pattern.starts_with(b"!"))
}

fn ignore_fields(record: &[u8]) -> io::Result<(&[u8], &[u8])> {
    let fields: Vec<&[u8]> = record.split(|b| *b == 0).collect();
    let [source, _line, pattern, _path, []] = fields.as_slice() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "`git check-ignore --verbose` gave {:?}, not one record of four fields",
                String::from_utf8_lossy(record)
            ),
        ));
    };
    Ok((source, pattern))
}

/// What an entry of a listing is, by the mode git records for it.
///
/// A symlink is mode `120000` and a submodule's gitlink `160000`, in the index and in every
/// commit's tree alike, so the two readers of a tree classify an entry the same way before
/// either reads a byte. Neither is a document: a symlink read through the filesystem yields
/// its target's bytes and read from a tree yields the target's path as text, and a checkout
/// without symlinks holds that text as a plain file; a gitlink names a commit of another
/// repository, under which the listing never descends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// Every entry whose mode marks neither a symlink nor a gitlink, a regular file most often;
    /// an untracked entry that is no symlink, a nested repository's directory included.
    File,
    /// A symlink, mode `120000`.
    Symlink,
    /// A submodule's gitlink, mode `160000`.
    Gitlink,
}

/// One entry of a listing: its project-relative path and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The path relative to the directory git was asked from.
    pub rel: PathBuf,
    /// What git records at that path.
    pub kind: EntryKind,
}

/// Every entry of the live listing with its kind: what git tracks, by the mode the index
/// records, plus what it neither tracks nor ignores, by what the working tree holds.
///
/// An untracked entry has no index mode, so its kind is read off the filesystem without
/// following it; a tracked one is classified by the index, which is what a checkout that
/// could not create the symlink still records.
///
/// This is the walk's source. `--cached` is unaffected by the ignore rules, which is why a
/// tracked file cannot leave the walk however the ignore rules are written; `--exclude-standard`
/// applies them to `--others` alone, which is where build output and on-demand directories are
/// dropped. Any other exclusion is the caller's to apply.
///
/// The second list is the untracked part, `--others`, so a report can say which of its files
/// git does not track. A file staged and never committed is tracked, and is not in it.
///
/// # Errors
///
/// An `Err` carrying git's reason where either `git ls-files` fails, as outside every
/// repository, as [`Invocation::output`] says. No failure answers an empty listing.
pub fn entries(root: &Path) -> io::Result<(Vec<Entry>, Vec<PathBuf>)> {
    let staged = git(root)
        .args(["ls-files", "-z", "-s", "--cached"])
        .output()?;
    let mut out: Vec<Entry> = nul_separated(&staged)
        .into_iter()
        .filter_map(mode_and_path)
        .collect();
    let others = git(root)
        .args(["ls-files", "-z", "--others", "--exclude-standard"])
        .paths()?;
    for rel in &others {
        let kind = match std::fs::symlink_metadata(root.join(rel)) {
            Ok(meta) if meta.file_type().is_symlink() => EntryKind::Symlink,
            _ => EntryKind::File,
        };
        out.push(Entry {
            rel: rel.clone(),
            kind,
        });
    }
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok((out, others))
}

/// One line of `ls-files -s` or `ls-tree -r`: the mode is the first field, the path follows
/// the first tab, and the fields between differ between the two and are read by nothing. The
/// first tab, because the fields hold none and the path may.
pub(crate) fn mode_and_path(line: &[u8]) -> Option<Entry> {
    let space = line.iter().position(|b| *b == b' ')?;
    let tab = line.iter().position(|b| *b == b'\t')?;
    let kind = match &line[..space] {
        b"120000" => EntryKind::Symlink,
        b"160000" => EntryKind::Gitlink,
        _ => EntryKind::File,
    };
    Some(Entry {
        rel: as_path(&line[tab + 1..]),
        kind,
    })
}

/// Paths in the index, including intent-to-add and ignored entries. A cleanup
/// must leave them intact even if a different checkout changes the ignore rules.
///
/// # Errors
///
/// Returns Git's error when the index cannot be listed.
pub(crate) fn indexed_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    git(root).args(["ls-files", "-z", "--cached"]).paths()
}

/// The first indexed path occupying a reserved directory, including aliases
/// differing only by ASCII case. A different host may fold the spelling.
///
/// # Errors
///
/// Returns Git's error when the index cannot be listed.
pub fn indexed_under(root: &Path, directory: &Path) -> io::Result<Option<PathBuf>> {
    Ok(indexed_paths(root)?.into_iter().find(|p| {
        let mut path = p.components();
        directory.components().all(|part| {
            path.next()
                .is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(part.as_os_str()))
        })
    }))
}

/// Whether `commit` records anything at `path`, a file or a directory, named from `root`.
///
/// # Errors
///
/// Returns Git's error when `commit` names no commit.
pub fn tracked_at(root: &Path, commit: &str, path: &str) -> io::Result<bool> {
    git(root)
        .args(["ls-tree", "--name-only", "-z", commit, "--", path])
        .output()
        .map(|out| !out.is_empty())
}

/// The files git both tracks and ignores.
///
/// The two states contradict each other silently: `--cached` lists such a file whatever the
/// ignore rules say, and `git check-ignore` skips paths the index holds, so a reader of the
/// ignore rules concludes the file is out of the tree while every listing holds it.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git ls-files` fails, as [`Invocation::output`] says.
pub fn tracked_and_ignored(root: &Path) -> io::Result<Vec<PathBuf>> {
    git(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--ignored",
            "--exclude-standard",
        ])
        .paths()
}

/// How one path target is spelled when git is asked whether the ignore rules cover it.
///
/// The trailing slash is the reference's own kind claim, and git needs it: a `dir/` pattern
/// matches a path git can tell is a directory, and a path that does not exist yet is a directory
/// only if the spelling says so.
/// Asking by the claim rather than by what is on disk is what makes the answer identical on a
/// fresh clone and a built tree.
///
/// On Windows the path is named with `/`, per `design@git@a-path-is-bytes`. A name that is not
/// UTF-8 is decoded with replacement characters.
pub fn ignore_query(target: &Path, claims_dir: bool) -> String {
    let mut out = named(target);
    if claims_dir && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// Which of these spellings the ignore rules cover, in one batch.
///
/// One process per run rather than one per reference: a project with a thousand path references
/// would otherwise spawn a thousand. `check-ignore` exits 1 when nothing matched, which is an
/// answer, and the empty input is answered without spawning anything at all.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git check-ignore` fails with another exit code than 1,
/// as [`Invocation::output`] says. Input whose every spelling is empty never fails.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
pub fn ignored(root: &Path, queries: &[String]) -> io::Result<HashSet<String>> {
    let wanted: Vec<&String> = queries.iter().filter(|q| !q.is_empty()).collect();
    if wanted.is_empty() {
        return Ok(HashSet::new());
    }
    let mut stdin = Vec::new();
    for query in &wanted {
        stdin.extend_from_slice(query.as_bytes());
        stdin.push(0);
    }
    let out = git(root)
        .args(["check-ignore", "-z", "--stdin"])
        // Nothing matched. A run whose every reference points at a tracked path takes this
        // arm, so reading it as a failure would fail the commonest tree there is.
        .accept(1)
        .stdin(stdin)
        .output()?;
    Ok(nul_strings(&out).into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{scratch_repository, write};

    /// The project carries its own rule, even inside another repository.
    /// A later negation can still uncover the directory.
    /// Mutations caught in `anchored_ignore_rule` by ignoring `!present` and by
    /// replacing the Git coverage query with `Ok(true)`.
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
        // git decides a `dir/` pattern on the spelling when the path is not on disk, and a
        // generated path never is on a fresh clone.
        assert_eq!(ignore_query(Path::new("target"), true), "target/");
        assert_eq!(ignore_query(Path::new("target"), false), "target");
        assert_eq!(ignore_query(Path::new("a/b.txt"), false), "a/b.txt");
        // Idempotent: a target that already carries the slash gains no second one.
        assert_eq!(ignore_query(Path::new("a/b/"), true), "a/b/");
    }

    #[test]
    fn an_empty_batch_asks_git_nothing_and_answers_nothing() {
        // No path reference in the tree means no process, and it must not mean a failure
        // either: this runs in a directory git may refuse.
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

    #[test]
    fn a_listing_line_is_classified_by_its_mode_in_both_formats() {
        // `ls-files -s`: mode, object, stage, tab, path. `ls-tree -r`: mode, type, object,
        // tab, path. The mode is the first field of both, and the path follows the last tab.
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

    /// The claim: `gitignore_files_cover` answers by the `.gitignore` files alone. A line of one
    /// covers the path, at the root or in the directory of a project nested in its repository; a
    /// negation a `.gitignore` ends on uncovers it; and a line of the clone's exclude file covers
    /// nothing, whether or not a `.gitignore` negation outranks it, so the answer is the same on a
    /// clone whose exclude file holds the line. Mutations: the test of the source's name made
    /// `!name.is_empty()`, and the test of the negation dropped; each caught here.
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

    /// The claim: a path the index holds is answered by the rules, as one it does not hold is,
    /// where `ignores` answers not ignored. Mutation: `--no-index` dropped; caught here.
    /// Listing other paths instead of cached ones in `indexed_paths` was caught here too.
    #[test]
    /// Case-sensitive comparison in `indexed_under` was caught here.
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

    /// The claim: a rule matches in the case it is written in, on a clone configured for a disk
    /// that folds case as on any other, so a `.gitignore` that spells the name in another case
    /// covers it nowhere. Mutation: `-c core.ignorecase=false` dropped; caught here.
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
    }

    /// The claim: the exclude file named by an absolute path, as git names it from a linked
    /// worktree, is no `.gitignore`, and an answer that is not one record of four fields is an
    /// error, never an answer. Mutation: the name read as the whole source; caught by the source
    /// `sub/.gitignore`.
    #[test]
    fn a_record_is_read_by_the_name_of_its_source() {
        let record = |source: &str, pattern: &str| {
            format!("{source}\x001\x00{pattern}\x00CLAUDE.local.md\x00").into_bytes()
        };
        let read = |r: &[u8]| covered_by_a_gitignore_file(r).expect("a record");
        assert!(!read(&record(
            "/home/u/r/.git/info/exclude",
            "CLAUDE.local.md"
        )));
        assert!(read(&record("sub/.gitignore", "CLAUDE.local.md")));
        assert!(read(&record(r"C:\r\sub\.gitignore", "CLAUDE.local.md")));
        assert!(!read(&record(".gitignore", "!CLAUDE.local.md")));
        assert!(read(&record(".gitignore", r"\!CLAUDE.local.md")));
        assert!(!read(b"\0\0\0CLAUDE.local.md\0"));
        assert!(covered_by_a_gitignore_file(b"").is_err());
        assert!(covered_by_a_gitignore_file(b".gitignore\x001\x00x\x00a\x00b\x00").is_err());
    }
}
