//! Reads the files of a commit, or those the next commit would hold, and stages generated files.
//! `design@check@staged-tree-source` explains how we ask git for the second.
//!
//! The functions here use the index that `GIT_INDEX_FILE` names, if it is set. Do not make them
//! refuse it as those on worktrees do. In a pre-commit hook that index is the one to read, per
//! `design@git@index-file-variable-kept`.

#[cfg(doc)]
use crate::invocation::Invocation;
use crate::invocation::{as_path, git, named, nul_separated, path_bytes};
use crate::listing::{mode_and_path, Entry, EntryKind};
use crate::objects::ObjectId;
use crate::repository::rev_parse;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

/// Which files to read. Both kinds come from git's objects, whatever the files on disk hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source<'a> {
    /// What `git commit` would record now, without `-a` or a path.
    Index,
    /// What the commit of this name holds.
    Commit(&'a str),
}

/// One file of a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub(crate) rel: PathBuf,
    pub(crate) kind: EntryKind,
    pub(crate) mode: String,
    pub(crate) oid: String,
}

impl SnapshotEntry {
    /// Its path and kind, in the form that [`entries`](crate::entries) gives for the files on disk.
    pub fn entry(&self) -> Entry {
        Entry {
            rel: self.rel.clone(),
            kind: self.kind,
        }
    }
}

/// The files of a snapshot below `root`, sorted by path and spelled from `root`. A project in a
/// subdirectory of its repository gets its own files and nothing from beside it.
///
/// For [`Source::Index`], ask [`unmerged`] first, since a path in conflict is an error here. If git
/// fails to say what HEAD is, that is taken for a repository without commits, and the list holds
/// only what the index changes, per `issue@git@rev-parse-answers-none-for-every-git-failure`.
///
/// # Errors
///
/// - Git fails, with its reason, as for a commit that does not exist.
/// - The index holds a path in conflict, or git describes a staged change in a way this does not
///   know.
pub fn snapshot_entries(root: &Path, source: Source) -> io::Result<Vec<SnapshotEntry>> {
    let base = match source {
        Source::Commit(sha) => Some(sha.to_string()),
        Source::Index => rev_parse(root, "HEAD"),
    };
    let mut listing: BTreeMap<PathBuf, SnapshotEntry> = BTreeMap::new();
    if let Some(base) = base {
        let listed = git(root).args(["ls-tree", "-r", "-z", &base]).output()?;
        for line in nul_separated(&listed) {
            if let Some(entry) = tree_line(line) {
                listing.insert(entry.rel.clone(), entry);
            }
        }
    }
    if source == Source::Index {
        // The staged changes on top of HEAD's files. `ls-files -s` would look simpler, but lists a
        // file added with `git add -N` just like a staged empty one. Before the first commit git
        // compares with an empty tree.
        //
        // - `--relative` keeps to the project and spells paths from it, as `ls-tree` does by
        //   itself.
        // - `--no-abbrev` gives whole ids. `--full-index` does not, together with `--raw`.
        // - `--ita-invisible-in-index` leaves out `git add -N`. That is git's default today.
        // - `--ignore-submodules=none` overrides `diff.ignoreSubmodules` and `.gitmodules`, which
        //   can hide a staged submodule.
        let changed = git(root)
            .args([
                "diff",
                "--cached",
                "--raw",
                "-z",
                "--no-renames",
                "--no-abbrev",
                "--no-color",
                "--relative",
                "--ita-invisible-in-index",
                "--ignore-submodules=none",
            ])
            .output()?;
        overlay(&mut listing, &changed)?;
    }
    Ok(listing.into_values().collect())
}

/// One line of `ls-tree -r -z`, which is `<mode> <type> <id>`, a tab and the path. The path can
/// hold a tab itself.
fn tree_line(line: &[u8]) -> Option<SnapshotEntry> {
    let tab = line.iter().position(|b| *b == b'\t')?;
    let fields: Vec<&[u8]> = line[..tab].split(|b| *b == b' ').collect();
    let [mode, _, oid] = fields[..] else {
        return None;
    };
    Some(SnapshotEntry {
        rel: as_path(&line[tab + 1..]),
        kind: kind_of(mode),
        mode: String::from_utf8_lossy(mode).into_owned(),
        oid: String::from_utf8_lossy(oid).into_owned(),
    })
}

/// Apply the output of `diff --cached --raw -z` to a listing. A header,
/// `:<old mode> <new mode> <old id> <new id> <letter>`, comes before each path. The letters `R` and
/// `C` do not come, because of `--no-renames`. An unknown letter is an error. If it were skipped,
/// the listing would be wrong and nothing would say so.
fn overlay(listing: &mut BTreeMap<PathBuf, SnapshotEntry>, raw: &[u8]) -> io::Result<()> {
    let mut fields = nul_separated(raw).into_iter();
    while let Some(header) = fields.next() {
        let Some(path) = fields.next() else {
            return Err(io::Error::other(
                "`git diff --cached --raw` printed a record with no path",
            ));
        };
        let header = String::from_utf8_lossy(header);
        let parts: Vec<&str> = header.trim_start_matches(':').split(' ').collect();
        let [_, mode, _, oid, status] = parts[..] else {
            return Err(io::Error::other(format!(
                "`git diff --cached --raw` printed a record this tool cannot read: {header}"
            )));
        };
        let rel = as_path(path);
        match status {
            "A" | "M" | "T" => {
                listing.insert(
                    rel.clone(),
                    SnapshotEntry {
                        rel,
                        kind: kind_of(mode.as_bytes()),
                        mode: mode.to_string(),
                        oid: oid.to_string(),
                    },
                );
            }
            "D" => {
                listing.remove(&rel);
            }
            "U" => {
                return Err(io::Error::other(format!(
                    "the index holds an unmerged path: {}",
                    named(&rel)
                )))
            }
            other => {
                return Err(io::Error::other(format!(
                    "`git diff --cached --raw` reported a change of kind `{other}` at {}, \
                     which this tool does not read",
                    named(&rel)
                )))
            }
        }
    }
    Ok(())
}

// Two other places turn a mode into a kind, and the comment on `EntryKind` names them. Change all
// three.
fn kind_of(mode: &[u8]) -> EntryKind {
    match mode {
        b"120000" => EntryKind::Symlink,
        b"160000" => EntryKind::Gitlink,
        _ => EntryKind::File,
    }
}

/// Whether something of the project at `root` is staged. What is staged beside the project does not
/// count. A submodule counts whatever the configuration says. Before the first commit, HEAD counts
/// as empty.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn index_differs_from_head(root: &Path) -> io::Result<bool> {
    let code = git(root)
        .args([
            "diff",
            "--cached",
            "--quiet",
            "--relative",
            "--ita-invisible-in-index",
            "--ignore-submodules=none",
        ])
        .accept(1)
        .code()?;
    Ok(code == 1)
}

/// The paths in conflict below `root`, each once. A merge or a rebase that stopped leaves them, and
/// git then refuses to commit.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn unmerged(root: &Path) -> io::Result<Vec<PathBuf>> {
    let listed = git(root).args(["ls-files", "-u", "-z"]).output()?;
    // One line for each version of the file, so up to three in a row for one path.
    let mut out: Vec<PathBuf> = nul_separated(&listed)
        .into_iter()
        .filter_map(mode_and_path)
        .map(|e| e.rel)
        .collect();
    out.dedup();
    Ok(out)
}

/// Stage each of `files` with its text, and take `retired` out of the index, all in one write. The
/// files on disk are neither read nor changed.
///
/// A path that the index holds keeps its mode and its `skip-worktree` mark. It loses an
/// `assume-unchanged` mark. **A written path that is in conflict counts as resolved afterwards**,
/// with the text given here. A new path becomes an ordinary file.
///
/// The `skip-worktree` marks are set again in a second write. If only that one fails, everything is
/// staged and the marks are gone.
///
/// # Errors
///
/// - A path is named twice, or one written path lies below another.
/// - A path in `retired` is not a regular file in the index, or is in conflict.
/// - A written path is a directory, a symlink or a submodule in the index, or lies below an entry
///   that is not retired here.
/// - Git fails, with its reason.
///
/// Nothing is staged in the first three cases, and the error says what to change.
///
/// # Panics
///
/// As [`Invocation::output`].
pub fn stage_edition(
    root: &Path,
    files: &[(PathBuf, String)],
    retired: &[PathBuf],
) -> io::Result<()> {
    if files.is_empty() && retired.is_empty() {
        return Ok(());
    }
    // Each path once, with `true` if it is written. Given two lines for one path, git takes the
    // last one without a word.
    let mut edition: BTreeMap<&Path, bool> = BTreeMap::new();
    let changes = files.iter().map(|(rel, _)| (rel.as_path(), true));
    for (rel, written) in changes.chain(retired.iter().map(|rel| (rel.as_path(), false))) {
        match edition.insert(rel, written) {
            Some(before) if before == written => {
                return Err(io::Error::other(format!(
                    "{} is named twice in one edition, and only one of its changes could be \
                     staged: name each path once",
                    named(rel)
                )))
            }
            Some(_) => {
                return Err(io::Error::other(format!(
                    "{} is both written and retired in one edition: write it, or retire it, not \
                     both",
                    named(rel)
                )))
            }
            None => {}
        }
    }
    for (rel, _) in files {
        if let Some(ancestor) = rel
            .ancestors()
            .skip(1)
            .find(|a| edition.get(a) == Some(&true))
        {
            return Err(io::Error::other(format!(
                "{} and {} are both written in one edition, and a file at the first would hold \
                 the second under it: write only one of them",
                named(ancestor),
                named(rel)
            )));
        }
    }
    let retiring = |rel: &Path| edition.get(&rel) == Some(&false);
    let prefix = git(root).args(["rev-parse", "--show-prefix"]).output()?;
    let prefix = prefix.strip_suffix(b"\n").unwrap_or(&prefix).to_vec();
    // Ask for the directories above a written path too. If the index holds a file there,
    // `--index-info` would replace it without a word.
    let ancestors: std::collections::BTreeSet<&Path> = files
        .iter()
        .flat_map(|(rel, _)| rel.ancestors().skip(1))
        .filter(|a| !a.as_os_str().is_empty())
        .collect();
    let mut asked: Vec<OsString> = vec!["--literal-pathspecs".into(), "ls-files".into()];
    asked.extend(["-s", "-z", "--"].map(OsString::from));
    asked.extend(
        edition
            .keys()
            .chain(&ancestors)
            .map(|rel| rel.as_os_str().to_os_string()),
    );
    let staged = git(root).args(asked).output()?;
    // `<mode> <id> <stage>`, a tab and the path. A path in conflict has a line per stage, and the
    // last one counts here.
    let held: BTreeMap<PathBuf, (String, String, String)> = nul_separated(&staged)
        .into_iter()
        .filter_map(|line| {
            let tab = line.iter().position(|b| *b == b'\t')?;
            let fields: Vec<String> = line[..tab]
                .split(|b| *b == b' ')
                .map(|f| String::from_utf8_lossy(f).into_owned())
                .collect();
            let [mode, oid, stage] = <[String; 3]>::try_from(fields).ok()?;
            Some((as_path(&line[tab + 1..]), (mode, oid, stage)))
        })
        .collect();
    let mut removals = Vec::new();
    for rel in retired {
        match held.get(rel) {
            // Git takes a path that names a directory for all that is below it.
            None if held.keys().any(|staged| staged.starts_with(rel)) => {
                return Err(io::Error::other(format!(
                    "{} is a directory in the index, and retiring it would remove every entry \
                     under it: retire each file under it by its own path",
                    named(rel)
                )))
            }
            None => {
                return Err(io::Error::other(format!(
                    "{} is not in the index, and there is no file to retire: retire only a path \
                     the index holds",
                    named(rel)
                )))
            }
            Some((_, _, stage)) if stage != "0" => {
                return Err(io::Error::other(format!(
                    "{} is unmerged in the index, and retiring it would discard its conflict: \
                     resolve the conflict and stage its resolution first",
                    named(rel)
                )))
            }
            Some((mode, _, _)) if !matches!(mode.as_str(), "100644" | "100755") => {
                return Err(io::Error::other(format!(
                    "{} is staged as a symlink or a gitlink, mode {mode}, and an edition retires \
                     a regular file alone: remove that entry from the index with `git rm \
                     --cached`",
                    named(rel)
                )))
            }
            Some((_, oid, _)) => removals.push((rel, oid)),
        }
    }
    for (rel, _) in files {
        if held
            .keys()
            .any(|staged| staged != rel && staged.starts_with(rel) && !retiring(staged))
        {
            return Err(io::Error::other(format!(
                "{} is a directory in the index, and staging a file there would replace its \
                 entries: move the entries under it to another path, or remove them from the \
                 index with `git rm -r --cached`",
                named(rel)
            )));
        }
        if let Some((mode, _, _)) = held
            .get(rel)
            .filter(|(m, _, _)| !matches!(m.as_str(), "100644" | "100755"))
        {
            return Err(io::Error::other(format!(
                "{} is staged as a symlink or a gitlink, mode {mode}, and a generated file's text \
                 would be put under it: remove that entry from the index with `git rm --cached`",
                named(rel)
            )));
        }
        if let Some((ancestor, (mode, _, _))) = rel
            .ancestors()
            .skip(1)
            .filter(|a| !retiring(a))
            .find_map(|a| held.get_key_value(a))
        {
            return Err(io::Error::other(format!(
                "{} is an entry in the index, mode {mode}, and staging {} under it would remove \
                 that entry: retire it in the same edition, or remove it from the index with \
                 `git rm --cached`",
                named(ancestor),
                named(rel)
            )));
        }
    }
    let mut info = Vec::new();
    // Retired paths go first, since a written one can take the place of one. Mode 0 removes the
    // entry, whatever id follows.
    for (rel, oid) in removals {
        info.extend_from_slice(format!("0 {oid}\t").as_bytes());
        info.extend_from_slice(&prefix);
        info.extend_from_slice(&path_bytes(rel));
        info.push(0);
    }
    for (rel, text) in files {
        let oid = git(root)
            .args(["hash-object", "-w", "--stdin"])
            .stdin(text.as_bytes().to_vec())
            .output()?;
        let oid = String::from_utf8_lossy(&oid).trim().to_string();
        let mode = held.get(rel).map_or("100644", |(m, _, _)| m.as_str());
        info.extend_from_slice(format!("{mode} {oid}\t").as_bytes());
        info.extend_from_slice(&prefix);
        info.extend_from_slice(&path_bytes(rel));
        info.push(0);
    }
    // `--index-info` clears the marks of an entry. A file that a sparse checkout leaves out would
    // then be reported as deleted, so its mark is read here and set again after the write. Only the
    // written paths are asked for, and without a path `ls-files` would list everything.
    let mut skipped = Vec::new();
    if !files.is_empty() {
        let mut asked: Vec<OsString> = vec!["--literal-pathspecs".into(), "ls-files".into()];
        asked.extend(["-v", "-z", "--"].map(OsString::from));
        asked.extend(files.iter().map(|(rel, _)| rel.as_os_str().to_os_string()));
        let tagged = git(root).args(asked).output()?;
        for (tag, path) in tagged_entries(&tagged)? {
            // `s` stands for `skip-worktree` and `assume-unchanged` together.
            if matches!(tag, b'S' | b's') && !retiring(&as_path(path)) {
                skipped.extend_from_slice(path);
                skipped.push(0);
            }
        }
    }
    git(root)
        .args(["update-index", "-z", "--index-info"])
        .stdin(info)
        .output()?;
    if !skipped.is_empty() {
        git(root)
            .args(["update-index", "--skip-worktree", "-z", "--stdin"])
            .stdin(skipped)
            .output()?;
    }
    Ok(())
}

/// How to name a file of a snapshot to git, spelled from the directory git runs in. Without the
/// `./`, git would start at the top of the repository.
///
/// A name that is not UTF-8, or that holds `\` on Windows, comes out as another name, per
/// `issue@git@paths-are-decoded-outside-the-listings`.
pub fn object_name(source: Source, rel: &Path) -> String {
    match source {
        Source::Commit(sha) => format!("{sha}:./{}", named(rel)),
        Source::Index => format!(":./{}", named(rel)),
    }
}

#[cfg(test)]
mod object_naming {
    use super::*;

    /// Without the `./`, git would answer "missing" for every document of a project in a
    /// subdirectory.
    #[test]
    fn a_snapshot_object_is_named_relative_to_the_working_directory() {
        assert_eq!(
            object_name(Source::Commit("abc"), Path::new("docs/a.md")),
            "abc:./docs/a.md"
        );
        assert_eq!(object_name(Source::Commit("abc"), Path::new("")), "abc:./");
        assert_eq!(
            object_name(Source::Index, Path::new("docs/a.md")),
            ":./docs/a.md"
        );
        assert_eq!(object_name(Source::Index, Path::new("")), ":./");
    }

    /// `join` writes `\` on Windows, so only there can this fail.
    #[test]
    fn a_snapshot_object_at_a_joined_path_is_named_with_slashes() {
        let joined = Path::new("docs").join("a.md");
        assert_eq!(
            object_name(Source::Commit("abc"), &joined),
            "abc:./docs/a.md"
        );
        assert_eq!(object_name(Source::Index, &joined), ":./docs/a.md");
    }
}

/// The text files of `commit` that contain each of `words`, on whichever lines. `top` must be the
/// top of the worktree. A word counts inside a longer one as well.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn files_with_words(top: &Path, commit: &ObjectId, words: &[&str]) -> io::Result<Vec<PathBuf>> {
    // With `submodule.recurse` set, git would also list files of submodules, which are not in
    // `commit`.
    let mut args = vec![
        "grep",
        "--no-color",
        "-l",
        "-z",
        "-I",
        "-F",
        "--no-recurse-submodules",
        "--all-match",
    ];
    args.extend(words.iter().flat_map(|word| ["-e", *word]));
    args.extend([commit.as_str(), "--"]);
    // Exit code 1 says that no file matches.
    let listed = git(top).args(args).accept(1).output()?;
    // Each path comes as `<commit>:<path>`.
    let prefix = commit.as_str().len() + 1;
    Ok(nul_separated(&listed)
        .into_iter()
        .map(|line| as_path(&line[prefix..]))
        .collect())
}

/// The text of many files of one snapshot, read by one process.
///
/// A path that the snapshot does not hold is left out of the map, and so is a file that is not
/// UTF-8. Compare with what you asked for, or use [`blob_bytes`], which gives the bytes whatever
/// they are.
///
/// # Errors
///
/// Those of [`blob_bytes`].
///
/// # Panics
///
/// As [`blob_bytes`].
pub fn blobs(
    root: &Path,
    source: Source,
    paths: &[PathBuf],
) -> io::Result<BTreeMap<PathBuf, String>> {
    Ok(blob_bytes(root, source, paths)?
        .into_iter()
        .filter_map(|(rel, bytes)| Some((rel, String::from_utf8(bytes).ok()?)))
        .collect())
}

/// The bytes of many files of one snapshot, read by one process, since one process for each file
/// would be slow over a range of commits.
///
/// A path that the snapshot does not hold is left out of the map. **A [`Source::Commit`] that names
/// no commit is no error**, and gives an empty map.
///
/// On Windows, a path that holds `\` as a character gives the bytes of another file or none, per
/// `issue@git@paths-are-decoded-outside-the-listings`.
///
/// # Errors
///
/// Git fails, with its reason. Nothing runs if `paths` is empty.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input, as [`Invocation::output`]
/// says.
pub fn blob_bytes(
    root: &Path,
    source: Source,
    paths: &[PathBuf],
) -> io::Result<BTreeMap<PathBuf, Vec<u8>>> {
    if paths.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut stdin = Vec::new();
    // Taken from `object_name`, so that a change there holds here too.
    let prefix = object_name(source, Path::new(""));
    for rel in paths {
        stdin.extend_from_slice(prefix.as_bytes());
        stdin.extend_from_slice(&path_bytes(rel));
        stdin.push(0);
    }
    // `-Z` ends each request and each answer with NUL. A file name can hold a line break, and would
    // otherwise make two requests. Every later answer would go to the wrong path, and nothing would
    // report it, since the map is still full.
    let raw = git(root)
        .args(["cat-file", "--batch", "-Z"])
        .stdin(stdin)
        .output()?;
    Ok(read_batch(&raw, paths))
}

/// Pair the answers of `cat-file --batch -Z` with the paths asked for, in order. A file gives
/// `<id> <type> <size>`, NUL, its bytes and NUL. A miss gives `<request> missing` and NUL.
///
/// Go by the size and not by a separator, since a file can hold any byte. One answer misread would
/// shift all later ones onto the wrong path.
fn read_batch(raw: &[u8], paths: &[PathBuf]) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut at = 0usize;
    let mut wanted = paths.iter();
    while at < raw.len() {
        let end = match raw[at..].iter().position(|b| *b == 0) {
            Some(i) => at + i,
            None => break,
        };
        let header = String::from_utf8_lossy(&raw[at..end]).into_owned();
        at = end + 1;
        let Some(rel) = wanted.next() else { break };
        let Some(size) = header
            .rsplit(' ')
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|_| !header.ends_with(" missing"))
        else {
            // No bytes follow a miss.
            continue;
        };
        let body_end = (at + size).min(raw.len());
        out.insert(rel.clone(), raw[at..body_end].to_vec());
        // The NUL after the bytes.
        at = (body_end + 1).min(raw.len());
    }
    out
}

/// The tag and the path of each entry that `git ls-files -v -z` printed. `S` stands for
/// `skip-worktree`, `s` for that and `assume-unchanged`, any other lower-case letter for
/// `assume-unchanged` alone, `H` for no mark, and `M` for an entry in conflict (git 2.53.0).
///
/// # Errors
///
/// An entry without a tag.
pub(crate) fn tagged_entries(out: &[u8]) -> io::Result<Vec<(u8, &[u8])>> {
    nul_separated(out)
        .into_iter()
        .map(|entry| match entry {
            [tag, b' ', path @ ..] => Ok((*tag, path)),
            _ => Err(io::Error::other(format!(
                "`git ls-files -v -z` printed the entry `{}`, which holds no tag",
                String::from_utf8_lossy(entry)
            ))),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{scratch_repository, write};

    // A copy of the helper each package whose tests make a link holds, per
    // `design@knowledge-architect@platform-skips`.
    /// Makes `link` a symbolic link to `target`, a file or nothing yet. A relative target is written with
    /// the system's separator, since Windows follows no link whose relative target holds `/`.
    ///
    /// # Panics
    ///
    /// Where the machine refuses the link.
    #[track_caller]
    fn link_file(target: impl AsRef<Path>, link: impl AsRef<Path>) {
        let target: PathBuf = target.as_ref().components().collect();
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(target, link);
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(target, link);
        made.expect("a symbolic link");
    }

    /// The first file holds line breaks, as every document does. Read up to a line break, its
    /// answer would shift the ones after it onto the wrong paths.
    #[test]
    fn a_batch_answer_is_read_by_the_byte_count_its_header_states() {
        let paths = vec![
            PathBuf::from("a.md"),
            PathBuf::from("b.md"),
            PathBuf::from("c.md"),
        ];
        let first = "# A\n\nTwo lines.\n";
        let third = "# C\n";
        let raw = format!(
            "aaaa blob {}\0{first}\0b.md missing\0cccc blob {}\0{third}\0",
            first.len(),
            third.len()
        );
        let found = read_batch(raw.as_bytes(), &paths);
        assert_eq!(
            found.get(Path::new("a.md")).map(Vec::as_slice),
            Some(first.as_bytes())
        );
        assert_eq!(found.get(Path::new("b.md")), None, "a miss carries no body");
        assert_eq!(
            found.get(Path::new("c.md")).map(Vec::as_slice),
            Some(third.as_bytes())
        );
    }

    #[test]
    fn a_batch_with_nothing_in_it_answers_nothing() {
        assert!(read_batch(b"", &[PathBuf::from("a.md")]).is_empty());
        assert!(read_batch(b"aaaa blob 2\0hi\0", &[]).is_empty());
    }

    /// Sent line by line, the odd name would be two requests, and the plain file would get the
    /// bytes of another. Windows refuses the name, per `design@knowledge-architect@platform-skips`.
    #[cfg(unix)]
    #[test]
    fn a_newline_in_a_tracked_name_does_not_shift_the_answers_after_it() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-newline-").expect("a scratch directory");
        let repo = scratch.path();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
        ] {
            git(repo).args(args).output().expect("a repository");
        }
        let odd = PathBuf::from("aa\nbb.md");
        let plain = PathBuf::from("zz.md");
        std::fs::write(repo.join(&odd), "# Odd\n").expect("a document with an odd name");
        std::fs::write(repo.join(&plain), "# Plain\n").expect("a plain document");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-q", "-m", "two documents"])
            .output()
            .expect("a commit");
        let sha = rev_parse(repo, "HEAD").expect("the head");

        let read =
            blobs(repo, Source::Commit(&sha), &[odd.clone(), plain.clone()]).expect("both blobs");
        assert_eq!(read.get(&odd).map(String::as_str), Some("# Odd\n"));
        assert_eq!(
            read.get(&plain).map(String::as_str),
            Some("# Plain\n"),
            "the answer after the odd name is still its own"
        );

        // A miss repeats the request, line break included.
        let missing = PathBuf::from("mm\nnn.md");
        for source in [Source::Commit(&sha), Source::Index] {
            let read = blobs(repo, source, &[missing.clone(), odd.clone(), plain.clone()])
                .expect("the held blobs");
            assert_eq!(read.get(&missing), None, "a miss contributes no entry");
            assert_eq!(read.get(&odd).map(String::as_str), Some("# Odd\n"));
            assert_eq!(read.get(&plain).map(String::as_str), Some("# Plain\n"));
        }
    }

    /// `git write-tree` says what a commit would hold, and the listing has to agree.
    ///
    /// The project lies in a subdirectory, with a staged change beside it, so that a listing of the
    /// whole repository shows. The index holds what a simpler listing gets wrong, which is a file
    /// added with `git add -N`, a staged empty file, a staged deletion, a file edited after it was
    /// staged, a symlink and a submodule.
    #[test]
    fn the_index_snapshot_is_the_tree_a_commit_would_record() {
        let scratch = scratch_repository("staged");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "keep.md", "# Keep\n");
        write(&project, "gone.md", "# Gone\n");
        write(&project, "changed.md", "# Committed\n");
        write(repo, "other/o.md", "# Other\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "the base"])
            .output()
            .expect("a commit");
        let head = rev_parse(repo, "HEAD").expect("the head");

        write(&project, "changed.md", "# Staged\n");
        write(&project, "empty.md", "");
        write(&project, "ita.md", "# Intent to add\n");
        write(repo, "other/o.md", "# Other, staged\n");
        git(&project)
            .args(["add", "changed.md", "empty.md", "../other/o.md"])
            .output()
            .expect("staged");
        git(&project)
            .args(["add", "-N", "ita.md"])
            .output()
            .expect("intent to add");
        git(&project)
            .args(["rm", "-q", "gone.md"])
            .output()
            .expect("a staged deletion");
        let target = String::from_utf8(
            git(&project)
                .args(["hash-object", "-w", "--stdin"])
                .stdin(b"keep.md".to_vec())
                .output()
                .expect("a symlink target"),
        )
        .expect("an id");
        // `--cacheinfo` names a path from the repository's root, not from the working directory.
        for info in [
            format!("120000,{},proj/link.md", target.trim()),
            format!("160000,{head},proj/sub"),
        ] {
            git(&project)
                .args(["update-index", "--add", "--cacheinfo", &info])
                .output()
                .expect("an entry the working tree does not hold");
        }
        write(&project, "changed.md", "# Working\n");

        let listed = snapshot_entries(&project, Source::Index).expect("the index's snapshot");
        let names: Vec<PathBuf> = listed.iter().map(|e| e.rel.clone()).collect();
        let tree = String::from_utf8(
            git(&project)
                .args(["write-tree"])
                .output()
                .expect("the tree a commit would record"),
        )
        .expect("an id");
        let recorded = git(&project)
            .args(["ls-tree", "-r", "-z", "--name-only", tree.trim()])
            .paths()
            .expect("its listing");
        assert_eq!(names, recorded, "the listing is the tree a commit records");
        assert_eq!(
            names,
            ["changed.md", "empty.md", "keep.md", "link.md", "sub"]
                .map(PathBuf::from)
                .to_vec(),
            "scoped to the project, named from it, with no intent-to-add entry"
        );
        let kind = |rel: &str| {
            listed
                .iter()
                .find(|e| e.rel == Path::new(rel))
                .map(|e| e.kind)
        };
        assert_eq!(kind("link.md"), Some(EntryKind::Symlink));
        assert_eq!(kind("sub"), Some(EntryKind::Gitlink));
        assert_eq!(kind("changed.md"), Some(EntryKind::File));
        let staged_id = rev_parse(&project, ":./changed.md").expect("the staged blob");
        assert_eq!(
            listed
                .iter()
                .find(|e| e.rel == Path::new("changed.md"))
                .map(|e| e.oid.clone()),
            Some(staged_id),
            "the whole id of the staged blob"
        );
        let read = blobs(
            &project,
            Source::Index,
            &[PathBuf::from("changed.md"), PathBuf::from("keep.md")],
        )
        .expect("the staged blobs");
        assert_eq!(
            read.get(Path::new("changed.md")).map(String::as_str),
            Some("# Staged\n"),
            "the staged bytes, not the working tree's"
        );
        assert_eq!(
            read.get(Path::new("keep.md")).map(String::as_str),
            Some("# Keep\n")
        );
    }

    #[test]
    fn a_path_staged_as_another_kind_is_refused_naming_its_repair() {
        let scratch = scratch_repository("stage-refused");
        let repo = scratch.path();
        write(repo, "dir/index.md/inner.md", "# Inner\n");
        link_file("target.md", repo.join("link.md"));
        git(repo).args(["add", "-A"]).output().expect("staged");
        let before = git(repo)
            .args(["ls-files", "-s"])
            .output()
            .expect("a listing");
        let refusal = |rel: &str| {
            stage_edition(repo, &[(PathBuf::from(rel), "# New\n".to_string())], &[])
                .expect_err("refused")
                .to_string()
        };
        let directory = refusal("dir/index.md");
        assert!(
            directory.starts_with("dir/index.md is a directory in the index")
                && directory.ends_with(
                    ": move the entries under it to another path, or remove them from the index \
                 with `git rm -r --cached`"
                ),
            "{directory}"
        );
        let link = refusal("link.md");
        assert!(
            link.starts_with("link.md is staged as a symlink or a gitlink, mode 120000"),
            "{link}"
        );
        assert!(
            link.ends_with(": remove that entry from the index with `git rm --cached`"),
            "{link}"
        );
        let after = git(repo)
            .args(["ls-files", "-s"])
            .output()
            .expect("a listing");
        assert_eq!(before, after, "the index is as it was");
    }

    /// `update-index --index-info` clears the mark, with git 2.53.0. In a sparse checkout, git
    /// would then report the file as deleted. The mark is tested alone and together with
    /// `assume-unchanged`, since the two show as different letters.
    #[test]
    fn staging_a_generated_file_keeps_its_skip_worktree_bit() {
        let scratch = scratch_repository("stage-skip-worktree");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "docs/g.md", "# Old\n");
        write(&project, "docs/h.md", "# Old\n");
        write(&project, "docs/both.md", "# Old\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        for args in [
            vec!["update-index", "--skip-worktree", "proj/docs/g.md"],
            vec!["update-index", "--skip-worktree", "proj/docs/both.md"],
            vec!["update-index", "--assume-unchanged", "proj/docs/both.md"],
        ] {
            git(repo).args(args).output().expect("a flagged entry");
        }
        stage_edition(
            &project,
            &[
                (PathBuf::from("docs/g.md"), "# New\n".to_string()),
                (PathBuf::from("docs/h.md"), "# New\n".to_string()),
                (PathBuf::from("docs/both.md"), "# New\n".to_string()),
            ],
            &[],
        )
        .expect("staged");
        let tagged = String::from_utf8(
            git(repo)
                .args(["ls-files", "-v"])
                .output()
                .expect("a listing"),
        )
        .expect("text");
        assert!(tagged.lines().any(|l| l == "S proj/docs/g.md"), "{tagged}");
        assert!(tagged.lines().any(|l| l == "H proj/docs/h.md"), "{tagged}");
        // Either letter is right, since `assume-unchanged` need not survive.
        assert!(
            tagged
                .lines()
                .any(|l| l == "S proj/docs/both.md" || l == "s proj/docs/both.md"),
            "{tagged}"
        );
    }

    /// Git's `--index-info` takes paths from the top of the repository, and the project lies in a
    /// subdirectory.
    #[test]
    fn generated_files_are_staged_at_the_projects_paths_with_their_modes() {
        let scratch = scratch_repository("stage-generated");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "docs/g.md", "# Old\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["update-index", "--chmod=+x", "proj/docs/g.md"])
            .output()
            .expect("an executable entry");
        stage_edition(
            &project,
            &[
                (PathBuf::from("docs/g.md"), "# New\n".to_string()),
                (PathBuf::from("docs/added.md"), "# Added\n".to_string()),
            ],
            &[],
        )
        .expect("staged");
        let listed = String::from_utf8(
            git(repo)
                .args(["ls-files", "-s"])
                .output()
                .expect("a listing"),
        )
        .expect("text");
        let entry = |path: &str| {
            listed
                .lines()
                .find(|l| l.ends_with(&format!("\t{path}")))
                .map(|l| l.split(' ').next().unwrap_or_default().to_string())
        };
        assert_eq!(
            entry("proj/docs/g.md").as_deref(),
            Some("100755"),
            "{listed}"
        );
        assert_eq!(
            entry("proj/docs/added.md").as_deref(),
            Some("100644"),
            "{listed}"
        );
        assert_eq!(
            entry("docs/g.md"),
            None,
            "nothing at the repository's root: {listed}"
        );
        assert_eq!(
            blobs(&project, Source::Index, &[PathBuf::from("docs/g.md")])
                .expect("the staged blob")
                .get(Path::new("docs/g.md"))
                .map(String::as_str),
            Some("# New\n")
        );
        assert_eq!(
            std::fs::read_to_string(project.join("docs/g.md")).expect("the working file"),
            "# Old\n",
            "the working file is untouched"
        );
        assert!(!project.join("docs/added.md").exists());
    }

    /// A user's setting or a line in `.gitmodules` must not hide a staged submodule from the check.
    /// Both are set here.
    #[test]
    fn a_staged_submodule_change_is_listed_whatever_the_configuration_ignores() {
        let scratch = scratch_repository("submodule-ignored");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "keep.md", "# Keep\n");
        write(repo, "other/o.md", "# Other\n");
        write(
            &project,
            ".gitmodules",
            "[submodule \"s\"]\n\tpath = sub\n\turl = ./x\n\tignore = all\n",
        );
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "base"])
            .output()
            .expect("a commit");
        let head = rev_parse(repo, "HEAD").expect("the head");
        git(repo)
            .args(["config", "diff.ignoreSubmodules", "all"])
            .output()
            .expect("configured");

        // Only a change beside the project is staged.
        write(repo, "other/o.md", "# Other, staged\n");
        git(repo)
            .args(["add", "other/o.md"])
            .output()
            .expect("staged");
        assert!(!index_differs_from_head(&project).expect("an answer"));

        git(repo)
            .args([
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("160000,{head},proj/sub"),
            ])
            .output()
            .expect("a staged gitlink");
        assert!(index_differs_from_head(&project).expect("an answer"));
        let listed = snapshot_entries(&project, Source::Index).expect("the snapshot");
        assert_eq!(
            listed
                .iter()
                .find(|e| e.rel == Path::new("sub"))
                .map(|e| e.kind),
            Some(EntryKind::Gitlink),
            "{listed:?}"
        );
    }

    /// There is no HEAD to start from. A file added with `git add -N` is still left out.
    #[test]
    fn the_index_snapshot_holds_the_additions_alone_before_any_commit() {
        let scratch = scratch_repository("unborn");
        let repo = scratch.path();
        write(repo, "a.md", "# A\n");
        write(repo, "n.md", "# N\n");
        git(repo).args(["add", "a.md"]).output().expect("staged");
        git(repo)
            .args(["add", "-N", "n.md"])
            .output()
            .expect("intent to add");
        let names: Vec<PathBuf> = snapshot_entries(repo, Source::Index)
            .expect("the index's snapshot")
            .into_iter()
            .map(|e| e.rel)
            .collect();
        assert_eq!(names, vec![PathBuf::from("a.md")]);
    }

    /// The index holds it three times.
    #[test]
    fn an_unmerged_path_is_named_once() {
        let scratch = scratch_repository("unmerged");
        let repo = scratch.path();
        write(repo, "c.md", "base\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "base"])
            .output()
            .expect("a commit");
        git(repo)
            .args(["checkout", "-qb", "side"])
            .output()
            .expect("a branch");
        write(repo, "c.md", "side\n");
        git(repo)
            .args(["commit", "-qam", "side"])
            .output()
            .expect("a commit");
        git(repo)
            .args(["checkout", "-q", "-"])
            .output()
            .expect("back");
        write(repo, "c.md", "main\n");
        git(repo)
            .args(["commit", "-qam", "main"])
            .output()
            .expect("a commit");
        // The merge exits 1. We want the index it leaves.
        let _ = git(repo).args(["merge", "-q", "side"]).accept(1).output();
        assert_eq!(
            unmerged(repo).expect("a listing"),
            vec![PathBuf::from("c.md")]
        );
        assert!(
            snapshot_entries(repo, Source::Index).is_err(),
            "a `U` row is refused"
        );
    }

    /// The repository has a file of the same path at its own top, which must stay in the index.
    #[test]
    fn an_edition_writes_and_retires_at_the_projects_paths() {
        let scratch = scratch_repository("stage-edition");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "docs/kept.md", "# Old\n");
        write(&project, "docs/gone.md", "# Gone\n");
        write(repo, "docs/gone.md", "# Outside the project\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        stage_edition(
            &project,
            &[
                (PathBuf::from("docs/kept.md"), "# New\n".to_string()),
                (PathBuf::from("docs/added.md"), "# Added\n".to_string()),
            ],
            &[PathBuf::from("docs/gone.md")],
        )
        .expect("staged");
        let listed = git(repo)
            .args(["ls-files", "-z"])
            .paths()
            .expect("a listing");
        assert_eq!(
            listed,
            ["docs/gone.md", "proj/docs/added.md", "proj/docs/kept.md"]
                .map(PathBuf::from)
                .to_vec(),
            "the retirement at the project's path, not the repository root's"
        );
        assert_eq!(
            blobs(&project, Source::Index, &[PathBuf::from("docs/kept.md")])
                .expect("the staged blob")
                .get(Path::new("docs/kept.md"))
                .map(String::as_str),
            Some("# New\n")
        );
        assert_eq!(
            std::fs::read_to_string(project.join("docs/kept.md")).expect("the working file"),
            "# Old\n",
            "the written file's working bytes are untouched"
        );
        assert_eq!(
            std::fs::read_to_string(project.join("docs/gone.md")).expect("the working file"),
            "# Gone\n",
            "the retired file stays on disk"
        );
        assert!(!project.join("docs/added.md").exists());
    }
    #[test]
    fn refusing_a_retirement_leaves_the_entire_index_intact() {
        let scratch = scratch_repository("retire");
        let repo = scratch.path();
        write(repo, "keep.md", "original");
        write(repo, "dir/file.md", "inside");
        link_file("keep.md", repo.join("link.md"));
        git(repo).args(["add", "-A"]).output().unwrap();
        let index = || git(repo).args(["ls-files", "-s"]).output().unwrap();
        let original = index();
        for rel in ["dir", "absent", "keep.md", "link.md"] {
            let change = [(PathBuf::from("keep.md"), "edited".into())];
            assert!(
                stage_edition(repo, &change, &[PathBuf::from(rel)]).is_err(),
                "{rel}"
            );
            assert_eq!(index(), original);
        }
    }
}
