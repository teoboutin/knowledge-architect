//! Reads the history of commits: ranges, messages, merge bases, the blobs a range adds and the
//! paths where two trees differ. Why each call states so many options is in
//! `design@git@git-output-read-in-a-form-no-configuration-changes`.

#[cfg(doc)]
use crate::invocation::Invocation;
use crate::invocation::{git, nul_separated};
use crate::objects::{printed_id, read_commit_object, ObjectId, TreeChange};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

/// The commits a range names, oldest first, each after its parents.
///
/// Without `--topo-order`, a commit dated before its parent can come ahead of it where the range
/// holds a merge, per `grounding@version-control@configuration-changes-output`. The `commits`
/// command keeps the model of each commit for the next one, which helps only while the parent comes
/// right before.
///
/// A replace ref changes the answer, unlike that of [`commits_with_parents`], per
/// `issue@git@a-commit-s-tree-and-a-range-are-read-through-replace-refs`.
///
/// # Errors
///
/// Git fails, as on a range that names an unknown revision. The error carries its reason, as
/// [`Invocation::output`] says.
pub fn rev_list(root: &Path, range: &str) -> io::Result<Vec<ObjectId>> {
    let out = git(root)
        .args(["rev-list", "--reverse", "--topo-order", "--end-of-options"])
        .args([range])
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .map(|line| printed_id(line.as_bytes(), "`git rev-list`"))
        .collect()
}

/// Whether `range` may lack commits because the clone is shallow. Git shows the commits where the
/// clone was cut as commits without parents, and [`rev_list`] misses all that lies beyond them
/// without an error.
///
/// The answer is `true` for any commit without parents in a shallow clone, so also for the
/// project's real first commit.
///
/// # Errors
///
/// As [`rev_list`].
pub fn is_cut_short(root: &Path, range: &str) -> io::Result<bool> {
    if !crate::repository::is_shallow(root)? {
        return Ok(false);
    }
    git(root)
        .args(["rev-list", "--max-parents=0", "--end-of-options"])
        .args([range])
        .output()
        .map(|out| !out.is_empty())
}

/// Whether `range` holds commits that `tip` does not descend from. `main...HEAD` does once `main` has
/// moved, since it lists the commits of both sides.
///
/// # Errors
///
/// As [`rev_list`].
pub fn has_other_tips(root: &Path, range: &str, tip: &ObjectId) -> io::Result<bool> {
    git(root)
        .args(["rev-list", "--max-count=1", "--end-of-options", range])
        .args([format!("^{tip}")])
        .output()
        .map(|out| !out.is_empty())
}

/// A commit's message, subject and body, as the commit object stores it.
///
/// It is read by [`read_commit_object`] and not by `git log`, which can print a signature check
/// before it (`log.showSignature`), convert its encoding (`i18n.logOutputEncoding`) and add a
/// newline. A replace ref is not followed. Bytes that are not UTF-8 become U+FFFD, also where the
/// commit declares another encoding.
///
/// # Errors
///
/// `id` names no commit, or git fails. The error carries git's reason.
pub fn commit_message(root: &Path, id: &ObjectId) -> io::Result<String> {
    let object = read_commit_object(root, id)?;
    Ok(String::from_utf8_lossy(object.message()).into_owned())
}

/// The merge base of `a` and `b`, or `None` where they have none: their histories share no commit,
/// or the clone is shallow and lacks it. Where there are several, it is the one `git merge-base`
/// prints.
///
/// # Errors
///
/// Any other failure of git, with its reason.
pub fn merge_base(root: &Path, a: &ObjectId, b: &ObjectId) -> io::Result<Option<ObjectId>> {
    let (code, out) = git(root)
        .args(["merge-base", a.as_str(), b.as_str()])
        .accept(1)
        .code_and_output()?;
    if code == 1 {
        return Ok(None);
    }
    printed_id(&out, "`git merge-base`").map(Some)
}

/// The commits of `tip` that `base` does not have, oldest first, or `None` where the two have no
/// merge base.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn branch_commits(
    root: &Path,
    base: &ObjectId,
    tip: &ObjectId,
) -> io::Result<Option<Vec<ObjectId>>> {
    if merge_base(root, base, tip)?.is_none() {
        return Ok(None);
    }
    // Do not start at the merge base. After merges in both directions there are several, and the
    // range from one of them holds commits that `base` has.
    rev_list(root, &format!("{base}..{tip}")).map(Some)
}

/// For each of `words`, the commit in this clone whose identifier it begins, or `None` where it begins
/// none or several. A branch whose name looks like an identifier is not taken for one.
///
/// Nothing is fetched. A partial clone would otherwise ask its remote for an identifier it lacks.
/// Git before 2.45 ignores that setting.
///
/// # Errors
///
/// Git fails, with its reason.
///
/// # Panics
///
/// As [`added_blobs`].
pub fn commits_beginning_with(root: &Path, words: &[&str]) -> io::Result<Vec<Option<ObjectId>>> {
    let asked: String = words.iter().map(|w| format!("{w}^{{commit}}\n")).collect();
    let out = git(root)
        .args(["cat-file", "--batch-check=%(objectname) %(objecttype)"])
        .env("GIT_NO_LAZY_FETCH", "1")
        .stdin(asked.into_bytes())
        .output()?;
    let out = String::from_utf8_lossy(&out);
    let found: Vec<Option<ObjectId>> = out
        .lines()
        .zip(words)
        .map(|(line, word)| {
            let id = ObjectId::from_hex(line.strip_suffix(" commit")?)?;
            id.as_str().starts_with(word).then_some(id)
        })
        .collect();
    if found.len() != words.len() {
        return Err(io::Error::other(format!(
            "`git cat-file --batch-check` answered {} of {} questions",
            found.len(),
            words.len()
        )));
    }
    Ok(found)
}

/// Whether the commit `tip` is `id` or descends from it.
///
/// # Errors
///
/// Git fails, as when this clone has no such commit.
pub fn descends_from(root: &Path, tip: &ObjectId, id: &ObjectId) -> io::Result<bool> {
    git(root)
        .args(["merge-base", "--is-ancestor", id.as_str(), tip.as_str()])
        .accept(1)
        .code()
        .map(|code| code == 0)
}

/// One blob a range adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedBlob {
    /// The blob.
    pub id: ObjectId,
    /// Its size in bytes.
    pub size: u64,
    /// Each path where a commit of the range writes the blob, in the order the range first does so.
    pub paths: Vec<AddedPath>,
}

/// One path a blob is added under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedPath {
    /// The path from the top of the repository, as git's bytes with `/` between segments, per
    /// `design@git@a-path-is-bytes`.
    pub path: Vec<u8>,
    /// Each commit that writes the blob at the path, oldest first.
    pub commits: Vec<ObjectId>,
}

/// The blobs that the commits of `base..head` add or change a file to, except those in `base`'s own
/// tree. They come in the order the range first writes them, each with its size and every path and
/// commit that wrote it.
///
/// Only the first parent of a merge is followed. What a merged branch brought is reported against
/// the merge. A blob that the branch added and removed again before the merge is not reported,
/// although the history holds it.
///
/// `git rev-list --objects` would be simpler. It names a blob once, under one path, even when the
/// range copied it and deleted the original, per
/// `grounding@version-control@configuration-changes-output`.
///
/// The target of a symbolic link is a blob too. A submodule is not. Paths start at the top of the
/// repository even when `root` is a subdirectory. The stored objects are read, never what a replace
/// ref puts in their place.
///
/// # Errors
///
/// Git fails, with its reason, or prints a record this cannot read.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn added_blobs(root: &Path, base: &ObjectId, head: &ObjectId) -> io::Result<Vec<AddedBlob>> {
    let held: BTreeSet<ObjectId> = {
        let listed = git(root)
            .args([
                "--no-replace-objects",
                "ls-tree",
                "-r",
                "-z",
                "--full-tree",
                base.as_str(),
            ])
            .output()?;
        nul_separated(&listed)
            .into_iter()
            .filter_map(|line| {
                let tab = line.iter().position(|b| *b == b'\t')?;
                let fields: Vec<&[u8]> = line[..tab].split(|b| *b == b' ').collect();
                ObjectId::from_hex(&String::from_utf8_lossy(fields.get(2)?))
            })
            .collect()
    };
    let raw = git(root)
        .args([
            "--no-replace-objects",
            "-c",
            "log.showSignature=false",
            "log",
            "--raw",
            "--no-renames",
            "--no-abbrev",
            "-z",
            "--first-parent",
            // Not `-m`, which prints no record of what a merge brings along its first parent when
            // `log.diffMerges` is `combined`, `dense-combined`, `remerge` or `off` (git 2.53.0).
            "--diff-merges=first-parent",
            // With `diff.relative` set, git would drop the paths outside the working directory.
            "--no-relative",
            "--reverse",
            "--format=%H",
        ])
        .args([format!("{base}..{head}"), "--".to_string()])
        .output()?;
    let mut blobs = grouped(log_raw_additions(&raw)?, &held);
    if blobs.is_empty() {
        return Ok(blobs);
    }
    let asked: Vec<u8> = blobs
        .iter()
        .flat_map(|b| format!("{}\n", b.id).into_bytes())
        .collect();
    let checked = git(root)
        .args(["--no-replace-objects", "cat-file", "--batch-check"])
        .stdin(asked)
        .output()?;
    let sizes: BTreeMap<String, u64> = String::from_utf8_lossy(&checked)
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(' ');
            let id = fields.next()?;
            let (_, size) = (fields.next()?, fields.next()?.parse().ok()?);
            Some((id.to_string(), size))
        })
        .collect();
    for blob in &mut blobs {
        blob.size = *sizes.get(blob.id.as_str()).ok_or_else(|| {
            io::Error::other(format!(
                "`git cat-file --batch-check` gave no size for blob {}",
                blob.id
            ))
        })?;
    }
    Ok(blobs)
}

/// Groups `additions`, each a commit, the blob it writes and the path, by blob and then by path.
/// Blobs in `held` are left out. The caller must set each `size`, which is 0 here.
fn grouped(
    additions: Vec<(ObjectId, ObjectId, Vec<u8>)>,
    held: &BTreeSet<ObjectId>,
) -> Vec<AddedBlob> {
    let mut blobs: Vec<AddedBlob> = Vec::new();
    for (commit, id, path) in additions {
        if held.contains(&id) {
            continue;
        }
        let blob = match blobs.iter_mut().position(|b| b.id == id) {
            Some(i) => &mut blobs[i],
            None => {
                blobs.push(AddedBlob {
                    id,
                    size: 0,
                    paths: Vec::new(),
                });
                blobs.last_mut().expect("just pushed")
            }
        };
        match blob.paths.iter_mut().find(|p| p.path == path) {
            Some(p) => {
                if !p.commits.contains(&commit) {
                    p.commits.push(commit);
                }
            }
            None => blob.paths.push(AddedPath {
                path,
                commits: vec![commit],
            }),
        }
    }
    blobs
}

/// Reads the output of `git log --raw -z --format=%H` into a commit, a blob and a path for each
/// record that writes a blob.
///
/// A commit prints its id. Each of its records is a header, `:<old mode> <new mode> <old id> <new
/// id> <status>`, then the path, all ended by NUL. A newline comes before the first record of a
/// commit. The path is taken by its position, since it can itself begin with `:` or a newline.
///
/// A rename or copy record has two paths. The caller turns their detection off. With it on, the
/// second path would be read as a commit id and refused.
fn log_raw_additions(raw: &[u8]) -> io::Result<Vec<(ObjectId, ObjectId, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut commit: Option<ObjectId> = None;
    let mut fields = raw.split(|b| *b == 0);
    while let Some(field) = fields.next() {
        let field = trim_newlines(field);
        if field.is_empty() {
            continue;
        }
        if field[0] != b':' {
            commit = Some(printed_id(field, "`git log --raw`")?);
            continue;
        }
        let header = String::from_utf8_lossy(&field[1..]).into_owned();
        let path = fields.next().ok_or_else(|| {
            io::Error::other(format!(
                "`git log --raw` printed a record with no path: {header}"
            ))
        })?;
        let parts: Vec<&str> = header.split(' ').collect();
        let [_, mode, _, id, status] = parts[..] else {
            return Err(io::Error::other(format!(
                "`git log --raw` printed a record this tool cannot read: {header}"
            )));
        };
        let writes_blob = matches!(status, "A" | "M" | "T")
            && !matches!(mode.trim_start_matches('0'), "" | "40000" | "160000");
        if !writes_blob {
            continue;
        }
        let commit = commit.clone().ok_or_else(|| {
            io::Error::other("`git log --raw` printed a record before any commit")
        })?;
        out.push((
            commit,
            printed_id(id.as_bytes(), "`git log --raw`")?,
            path.to_vec(),
        ));
    }
    Ok(out)
}

fn trim_newlines(mut field: &[u8]) -> &[u8] {
    while let [b'\n', rest @ ..] = field {
        field = rest;
    }
    field
}

/// The commits of `base..head`, oldest first and each after its parents, with the parents git
/// names.
///
/// Replace refs are not followed. A line in `.git/info/grafts` still hides a parent, per
/// `grounding@version-control@replaced-objects`. A caller that must know that a commit is no merge
/// asks [`crate::read_commit_object`].
///
/// # Errors
///
/// Git fails, with its reason, or prints a line this cannot read.
pub fn commits_with_parents(
    root: &Path,
    base: &ObjectId,
    head: &ObjectId,
) -> io::Result<Vec<(ObjectId, Vec<ObjectId>)>> {
    let out = git(root)
        .args([
            "--no-replace-objects",
            "rev-list",
            "--parents",
            "--reverse",
            "--topo-order",
        ])
        .args([format!("{base}..{head}"), "--".to_string()])
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (commit, parents) = line.split_once(' ').unwrap_or((line, ""));
            let parents = parents
                .split(' ')
                .filter(|id| !id.is_empty())
                .map(|id| printed_id(id.as_bytes(), "`git rev-list --parents`"))
                .collect::<io::Result<Vec<_>>>()?;
            Ok((
                printed_id(commit.as_bytes(), "`git rev-list --parents`")?,
                parents,
            ))
        })
        .collect()
}

/// Names every path from the top, shows a moved file at both of its paths and runs no program of
/// the user's. With git 2.53.0 `diff-tree` does this without the rename and the relative option, so
/// no test fails when one is removed. They guard against a later option that turns either on.
///
/// A `.gitmodules` with `ignore = all` would hide that a submodule moved to another commit, and a
/// rewrite that compares two trees would not notice that it lost this.
const TREE_DIFF: [&str; 6] = [
    "-r",
    "--ignore-submodules=none",
    "--no-renames",
    "--no-relative",
    "--no-ext-diff",
    "--no-textconv",
];

/// The paths where the trees `from` and `to` differ in content or mode, each once, from the top of
/// the repository, as git's bytes. A moved file gives both of its paths. The list is empty where
/// the trees are equal.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn changed_paths(root: &Path, from: &ObjectId, to: &ObjectId) -> io::Result<Vec<Vec<u8>>> {
    let out = git(root)
        .args(["diff-tree", "-z", "--name-only"])
        .args(TREE_DIFF)
        .args([from.as_str(), to.as_str(), "--"])
        .output()?;
    Ok(nul_separated(&out)
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(<[u8]>::to_vec)
        .collect())
}

/// The changes that make the tree `to` out of `from`, as [`crate::write_tree`] names them, in git's
/// order. A moved file gives a removal and an addition. A file that becomes a directory gives its
/// removal beside the files below it, which `write_tree` does not take together.
///
/// With `patterns`, git's pathspecs, only the changes that one of them matches. `dir` is where they
/// start and can be any directory of the work tree. The paths of the answer start at the top.
///
/// # Errors
///
/// Git fails, with its reason, as on a pattern it cannot read, or prints a line this cannot read.
pub fn tree_changes(
    dir: &Path,
    from: &ObjectId,
    to: &ObjectId,
    patterns: &[String],
) -> io::Result<Vec<TreeChange>> {
    let out = git(dir)
        .args(["diff-tree", "-z", "--raw", "--no-abbrev"])
        .args(TREE_DIFF)
        .args([from.as_str(), to.as_str(), "--"])
        .args(patterns)
        .output()?;
    let fields = nul_separated(&out);
    let mut changes = Vec::new();
    // A record is `:<old mode> <new mode> <old id> <new id> <letter>`, then its path.
    for record in fields.chunks(2) {
        let [about, path] = record else { continue };
        let unread = || {
            io::Error::other(format!(
                "`git diff-tree` printed an unexpected line: {}",
                String::from_utf8_lossy(about)
            ))
        };
        let words: Vec<&[u8]> = about.split(|b| *b == b' ').collect();
        let [_, mode, _, id, letter] = words[..] else {
            return Err(unread());
        };
        let path = path.to_vec();
        changes.push(if letter == b"D" {
            TreeChange::Remove { path }
        } else {
            TreeChange::Put {
                path,
                mode: String::from_utf8(mode.to_vec()).map_err(|_| unread())?,
                id: printed_id(id, "`git diff-tree`")?,
            }
        });
    }
    Ok(changes)
}

/// The files that git takes for moved between the trees `from` and `to`, each with its old and its
/// new path. Half of the content has to be the same, as `git log --follow` asks by default.
///
/// With `copies`, also a new file that resembles one which changed in the same step and is still
/// there. `git log --follow` goes on there too. A file copied from one that did not change is not
/// found, since git would have to compare each new file with the whole tree.
///
/// Git compares every pair, however many there are. Under its default limit it gives up on a large
/// commit and exits 0, so that a moved file looks like a removed one.
///
/// # Errors
///
/// Git fails, with its reason.
pub fn renames(
    root: &Path,
    from: &ObjectId,
    to: &ObjectId,
    copies: bool,
) -> io::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let which = if copies {
        ["--find-copies=50%", "--diff-filter=RC"]
    } else {
        ["--find-renames=50%", "--diff-filter=R"]
    };
    let out = git(root)
        .args(["diff-tree", "-z", "-r", "--name-status"])
        .args(which)
        .args(["-l0", "--no-relative"])
        .args(["--no-ext-diff", "--no-textconv"])
        .args([from.as_str(), to.as_str(), "--"])
        .output()?;
    Ok(nul_separated(&out)
        .chunks(3)
        .filter_map(|record| match record {
            [_, old, new] => Some((old.to_vec(), new.to_vec())),
            _ => None,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, hash_raw, isolated_repository, write};
    use crate::objects::{write_tree, TreeChange};
    use crate::repository::commit_of;
    use crate::repository::rev_parse;
    use crate::snapshot::{blobs, snapshot_entries, Source};
    use std::path::PathBuf;

    /// With `log.showSignature` set, `git log` would print what the signature program says before
    /// the message. The program here writes to its stderr, as gpg does.
    #[test]
    fn a_message_is_read_from_the_object_whatever_the_log_configuration() {
        let scratch = isolated_repository("message-object");
        let repo = scratch.path();
        let base = commit_all(repo, "base");
        let tree = crate::objects::read_commit_object(repo, &base)
            .expect("the base")
            .tree();
        let raw = format!(
            "tree {}\nauthor a <a@b> 1 +0000\ncommitter a <a@b> 1 +0000\n\
             gpgsig -----BEGIN PGP SIGNATURE-----\n \n abc\n -----END PGP SIGNATURE-----\n\n\
             the subject\n\nthe body\n",
            tree.as_str()
        );
        let signed = hash_raw(repo, "commit", raw.as_bytes());
        let gpg = repo.join(".git").join("klarch-fake-gpg");
        std::fs::write(&gpg, "#!/bin/sh\necho FAKE-GPG >&2\nexit 0\n").expect("a program");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&gpg, std::fs::Permissions::from_mode(0o755))
                .expect("executable");
        }
        for (key, value) in [
            ("log.showSignature", "true"),
            ("gpg.program", gpg.to_str().expect("a UTF-8 path")),
        ] {
            git(repo)
                .args(["config", key, value])
                .output()
                .expect("configured");
        }
        let message = commit_message(repo, &signed).expect("a message");
        assert_eq!(message, "the subject\n\nthe body\n");
        // A replace ref is not followed.
        git(repo)
            .args(["replace", signed.as_str(), base.as_str()])
            .output()
            .expect("replaced");
        assert_eq!(
            commit_message(repo, &signed).expect("a message"),
            "the subject\n\nthe body\n"
        );
    }

    #[test]
    fn a_range_walks_the_parent_chain_and_each_message_comes_back_whole() {
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-range-").expect("a scratch directory");
        let repo = scratch.path();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
        ] {
            git(repo).args(args).output().expect("a repository");
        }
        let mut shas = Vec::new();
        for (n, subject) in ["the first", "the second", "the third"].iter().enumerate() {
            std::fs::write(repo.join(format!("{n}.md")), "# A\n").expect("a document");
            git(repo).args(["add", "-A"]).output().expect("staged");
            git(repo)
                .args(["commit", "-q", "-m", &format!("{subject}\n\nA body.")])
                .output()
                .expect("a commit");
            shas.push(commit_of(repo, "HEAD").expect("the new head"));
        }
        let walked = rev_list(repo, &format!("{}..HEAD", shas[0])).expect("a range");
        assert_eq!(walked, shas[1..], "oldest first, along the parent chain");
        let message = commit_message(repo, &shas[1]).expect("a message");
        assert!(message.starts_with("the second\n\nA body."), "{message:?}");
        assert_eq!(rev_parse(repo, "nowhere-at-all").expect("asked"), None);
        assert_eq!(
            rev_parse(repo, &format!("{}^", shas[0])).expect("asked"),
            None,
            "a root commit has no first parent"
        );
        let listed: Vec<PathBuf> = snapshot_entries(repo, Source::Commit(&shas[2]))
            .expect("a tree listing")
            .into_iter()
            .map(|e| e.rel)
            .collect();
        assert_eq!(
            listed,
            vec![
                PathBuf::from("0.md"),
                PathBuf::from("1.md"),
                PathBuf::from("2.md")
            ]
        );
        let read = blobs(repo, Source::Commit(&shas[2]), &listed).expect("its blobs");
        assert_eq!(read.len(), 3);
        assert_eq!(
            read.get(Path::new("1.md")).map(String::as_str),
            Some("# A\n")
        );
    }

    /// A large file copied and then deleted at its first path must be found under both. The end of
    /// the test shows that `rev-list --objects` names it once, which is why it is not used. The
    /// file `early.txt` exists only before the base, so it shows when the range starts too early.
    #[test]
    fn the_blobs_a_range_adds_are_reported_under_every_path_with_their_commits() {
        let scratch = isolated_repository("added-blobs");
        let repo = scratch.path();
        write(repo, "early.txt", "before the base\n");
        commit_all(repo, "early");
        std::fs::remove_file(repo.join("early.txt")).expect("removed");
        write(repo, "small.txt", "small\n");
        let base = commit_all(repo, "base");
        let big = "big\n".repeat(100);
        write(repo, "big1", &big);
        let c1 = commit_all(repo, "add big1");
        write(repo, "big2", &big);
        let c2 = commit_all(repo, "copy to big2");
        std::fs::remove_file(repo.join("big1")).expect("removed");
        write(repo, "dir/small-copy.txt", "small\n");
        write(repo, "small.txt", "changed\n");
        let c3 = commit_all(repo, "delete big1, copy and change small");

        let found = added_blobs(repo, &base, &c3).expect("the blobs");
        type Shown = (u64, Vec<(String, Vec<ObjectId>)>);
        let shown: Vec<Shown> = found
            .iter()
            .map(|b| {
                let paths = b
                    .paths
                    .iter()
                    .map(|p| {
                        (
                            String::from_utf8_lossy(&p.path).into_owned(),
                            p.commits.clone(),
                        )
                    })
                    .collect();
                (b.size, paths)
            })
            .collect();
        assert_eq!(
            shown,
            [
                (
                    400,
                    vec![
                        ("big1".to_string(), vec![c1.clone()]),
                        ("big2".to_string(), vec![c2])
                    ]
                ),
                (8, vec![("small.txt".to_string(), vec![c3.clone()])]),
            ]
        );
        let big_id = &found[0].id;
        let listed = git(repo)
            .args(["rev-list", "--objects", &format!("{base}..{c3}")])
            .output()
            .expect("the objects");
        let named: Vec<String> = String::from_utf8_lossy(&listed)
            .lines()
            .filter(|l| l.starts_with(big_id.as_str()))
            .map(str::to_string)
            .collect();
        assert_eq!(
            named,
            [format!("{big_id} big2")],
            "rev-list --objects, measured"
        );
        assert!(added_blobs(repo, &c3, &c3)
            .expect("an empty range")
            .is_empty());
    }

    /// A commit written raw, so that a test chooses its parents and date.
    fn raw_commit(repo: &Path, tree: &ObjectId, parents: &[&ObjectId], seconds: u32) -> ObjectId {
        let parents: String = parents.iter().map(|p| format!("parent {p}\n")).collect();
        hash_raw(
            repo,
            "commit",
            format!(
                "tree {tree}\n{parents}author A <a@x> {seconds} +0000\n\
                 committer C <c@x> {seconds} +0000\n\ncommit {seconds}\n"
            )
            .as_bytes(),
        )
    }

    /// What a user has configured must not hide an added file. `log.diffMerges=combined` would hide
    /// what a merge brings, `diff.relative` the paths outside `sub`, and `diff.renames` the new
    /// path of the moved file. The range also turns a link into a file and adds a submodule, which
    /// is no blob. The file from the side branch is reported once, against the merge.
    #[test]
    fn the_blobs_a_range_adds_hold_a_merge_a_type_change_and_a_rename_under_any_configuration() {
        let scratch = isolated_repository("added-blobs-configured");
        let repo = scratch.path();
        for (key, value) in [
            ("log.diffMerges", "combined"),
            ("diff.relative", "true"),
            ("diff.renames", "true"),
        ] {
            git(repo)
                .args(["config", key, value])
                .output()
                .expect("configured");
        }
        let sub = repo.join("sub");
        std::fs::create_dir_all(&sub).expect("a subdirectory");
        let blob = |text: &str| hash_raw(repo, "blob", text.as_bytes());
        let put = |path: &str, mode: &str, id: &ObjectId| TreeChange::Put {
            path: path.as_bytes().to_vec(),
            mode: mode.to_string(),
            id: id.clone(),
        };
        let (target, file, moved, side) = (
            blob("target"),
            blob("now a file\n"),
            blob("to be moved\n"),
            blob("from the side\n"),
        );
        let base_tree = write_tree(repo, None, &[put("ln", "120000", &target)]).expect("a tree");
        let base = raw_commit(repo, &base_tree, &[], 1_000_000_000);
        let c1_tree = write_tree(
            repo,
            Some(&base_tree),
            &[
                put("ln", "100644", &file),
                put("mod", "160000", &base),
                put("moved.txt", "100644", &moved),
            ],
        )
        .expect("a tree");
        let c1 = raw_commit(repo, &c1_tree, &[&base], 1_000_000_001);
        let c2_tree = write_tree(
            repo,
            Some(&c1_tree),
            &[
                TreeChange::Remove {
                    path: b"moved.txt".to_vec(),
                },
                put("sub/renamed.txt", "100644", &moved),
            ],
        )
        .expect("a tree");
        let c2 = raw_commit(repo, &c2_tree, &[&c1], 1_000_000_002);
        let side_tree =
            write_tree(repo, Some(&c2_tree), &[put("side.txt", "100644", &side)]).expect("a tree");
        let s1 = raw_commit(repo, &side_tree, &[&c2], 1_000_000_003);
        let merge = raw_commit(repo, &side_tree, &[&c2, &s1], 1_000_000_004);

        let found = added_blobs(&sub, &base, &merge).expect("the blobs");
        type Shown = (ObjectId, u64, Vec<(String, Vec<ObjectId>)>);
        let shown: Vec<Shown> = found
            .into_iter()
            .map(|b| {
                let paths = b
                    .paths
                    .into_iter()
                    .map(|p| (String::from_utf8_lossy(&p.path).into_owned(), p.commits))
                    .collect();
                (b.id, b.size, paths)
            })
            .collect();
        assert_eq!(
            shown,
            [
                (file, 11, vec![("ln".to_string(), vec![c1.clone()])]),
                (
                    moved,
                    12,
                    vec![
                        ("moved.txt".to_string(), vec![c1]),
                        ("sub/renamed.txt".to_string(), vec![c2])
                    ]
                ),
                (side, 14, vec![("side.txt".to_string(), vec![merge])]),
            ]
        );
    }

    /// Each of the three replace refs covers one of the reads: the base's tree, the log of the
    /// range and the sizes. The added `y` is also in the replacement of the base, so it would be
    /// missing if that were read.
    #[test]
    fn the_blobs_a_range_adds_are_the_stored_objects_whatever_a_replace_ref_says() {
        let scratch = isolated_repository("added-blobs-replaced");
        let repo = scratch.path();
        let blob = |text: &str| hash_raw(repo, "blob", text.as_bytes());
        let put = |path: &str, id: &ObjectId| TreeChange::Put {
            path: path.as_bytes().to_vec(),
            mode: "100644".to_string(),
            id: id.clone(),
        };
        let (small, big, other, y, z, longer) = (
            blob("small\n"),
            blob("big\n"),
            blob("other big\n"),
            blob("y\n"),
            blob("z\n"),
            blob("a longer z\n"),
        );
        let base_tree = write_tree(repo, None, &[put("small.txt", &small)]).expect("a tree");
        let base = raw_commit(repo, &base_tree, &[], 1_000_000_000);
        let c1_tree = write_tree(repo, Some(&base_tree), &[put("big1", &big)]).expect("a tree");
        let c1 = raw_commit(repo, &c1_tree, &[&base], 1_000_000_001);
        let c2_tree =
            write_tree(repo, Some(&c1_tree), &[put("y", &y), put("z", &z)]).expect("a tree");
        let c2 = raw_commit(repo, &c2_tree, &[&c1], 1_000_000_002);
        type Shown = (ObjectId, u64, Vec<(String, Vec<ObjectId>)>);
        let shown = || -> Vec<Shown> {
            added_blobs(repo, &base, &c2)
                .expect("the blobs")
                .into_iter()
                .map(|b| {
                    let paths = b
                        .paths
                        .into_iter()
                        .map(|p| (String::from_utf8_lossy(&p.path).into_owned(), p.commits))
                        .collect();
                    (b.id, b.size, paths)
                })
                .collect()
        };
        let stored = shown();
        assert_eq!(
            stored,
            [
                (big.clone(), 4, vec![("big1".to_string(), vec![c1.clone()])]),
                (y.clone(), 2, vec![("y".to_string(), vec![c2.clone()])]),
                (z.clone(), 2, vec![("z".to_string(), vec![c2.clone()])]),
            ]
        );

        let replaced_base_tree =
            write_tree(repo, Some(&base_tree), &[put("y", &y)]).expect("a tree");
        let replaced_base = raw_commit(repo, &replaced_base_tree, &[], 1_000_000_010);
        let replaced_c1_tree =
            write_tree(repo, Some(&base_tree), &[put("big1", &other)]).expect("a tree");
        let replaced_c1 = raw_commit(repo, &replaced_c1_tree, &[&base], 1_000_000_011);
        for (object, replacement) in [(&base, &replaced_base), (&c1, &replaced_c1), (&z, &longer)] {
            git(repo)
                .args(["replace", object.as_str(), replacement.as_str()])
                .output()
                .expect("a replace ref");
        }
        assert_eq!(shown(), stored);
    }

    /// `a` is dated before its parent `b`, so an order by date would list it first. That takes a
    /// second branch such as `c`. In a linear history git gives the right order by date too.
    #[test]
    fn the_commits_of_a_range_follow_the_parents_whatever_their_dates() {
        let scratch = isolated_repository("with-parents-skew");
        let repo = scratch.path();
        let tree = write_tree(repo, None, &[]).expect("the empty tree");
        let base = raw_commit(repo, &tree, &[], 100);
        let b = raw_commit(repo, &tree, &[&base], 400);
        let a = raw_commit(repo, &tree, &[&b], 101);
        let c = raw_commit(repo, &tree, &[&b], 300);
        let m = raw_commit(repo, &tree, &[&a, &c], 500);
        let listed: Vec<ObjectId> = commits_with_parents(repo, &base, &m)
            .expect("the range")
            .into_iter()
            .map(|(commit, _)| commit)
            .collect();
        let at = |id: &ObjectId| listed.iter().position(|c| c == id).expect("listed");
        assert_eq!(listed.len(), 4);
        assert!(
            at(&b) < at(&a) && at(&b) < at(&c) && at(&m) == 3,
            "{listed:?}"
        );
        assert_eq!(
            rev_list(repo, &format!("{base}..{m}")).expect("the range"),
            listed
        );
    }

    /// A file is moved here so that rename detection, which would name only its new path, shows.
    #[test]
    fn two_trees_differ_by_every_path_added_removed_or_changed() {
        let scratch = isolated_repository("changed-paths");
        let repo = scratch.path();
        let tree = |files: &[(&str, &ObjectId)]| {
            let changes: Vec<TreeChange> = files
                .iter()
                .map(|(path, id)| TreeChange::Put {
                    path: path.as_bytes().to_vec(),
                    mode: "100644".to_string(),
                    id: (*id).clone(),
                })
                .collect();
            write_tree(repo, None, &changes).expect("a tree")
        };
        let base = hash_raw(repo, "blob", b"one\n");
        let changed = hash_raw(repo, "blob", b"two\n");
        let t0 = tree(&[("a.md", &base)]);
        let t1 = tree(&[("a.md", &changed)]);
        let moved = tree(&[("d/b.md", &base)]);

        assert_eq!(
            changed_paths(repo, &t0, &t1).expect("read"),
            [b"a.md".to_vec()]
        );
        assert_eq!(
            changed_paths(repo, &t0, &moved).expect("read"),
            [b"a.md".to_vec(), b"d/b.md".to_vec()]
        );
        assert!(changed_paths(repo, &t0, &t0).expect("read").is_empty());
    }

    /// Unrelated histories are `None`, while a commit that does not exist is an error. Git exits 1
    /// for the first alone.
    #[test]
    fn a_merge_base_is_none_only_where_the_histories_share_no_commit() {
        let scratch = isolated_repository("merge-base");
        let repo = scratch.path();
        write(repo, "a.md", "a\n");
        let base = commit_all(repo, "base");
        write(repo, "a.md", "b\n");
        let head = commit_all(repo, "head");
        git(repo)
            .args(["checkout", "-q", "--orphan", "other"])
            .output()
            .expect("an orphan branch");
        let other = commit_all(repo, "unrelated");
        assert_eq!(
            merge_base(repo, &base, &head).expect("a base"),
            Some(base.clone())
        );
        assert_eq!(merge_base(repo, &other, &head).expect("none"), None);
        let missing = ObjectId::from_hex(&"1".repeat(40)).expect("an id");
        assert!(merge_base(repo, &missing, &head).is_err());
    }

    /// The branch excludes what came after the fork on main, and is `None`, not empty, for
    /// unrelated histories. After each branch has merged the other, there are two merge bases.
    #[test]
    fn a_branch_is_the_commits_that_its_base_does_not_have() {
        let scratch = isolated_repository("branch-commits");
        let repo = scratch.path();
        write(repo, "a.md", "a\n");
        let fork = commit_all(repo, "fork");
        write(repo, "a.md", "main\n");
        let main = commit_all(repo, "main");
        git(repo)
            .args(["checkout", "-q", "-b", "side", fork.as_str()])
            .output()
            .expect("a side branch");
        write(repo, "b.md", "1\n");
        let one = commit_all(repo, "one");
        write(repo, "b.md", "2\n");
        let two = commit_all(repo, "two");
        assert_eq!(
            branch_commits(repo, &main, &two).expect("a branch"),
            Some(vec![one, two.clone()])
        );
        let tree = write_tree(repo, None, &[]).expect("the empty tree");
        let main_merged = raw_commit(repo, &tree, &[&main, &two], 100);
        let side_merged = raw_commit(repo, &tree, &[&two, &main], 100);
        assert_eq!(
            branch_commits(repo, &main_merged, &side_merged).expect("a branch"),
            Some(vec![side_merged])
        );
        git(repo)
            .args(["checkout", "-q", "--orphan", "other"])
            .output()
            .expect("an orphan branch");
        let other = commit_all(repo, "unrelated");
        assert_eq!(branch_commits(repo, &other, &two).expect("none"), None);
    }

    /// A branch can have a name that looks like an identifier, and Git prefers it. The blob shows that
    /// other objects are passed over, and the missing ones that the answers keep their places.
    #[test]
    fn a_word_names_the_commit_whose_identifier_it_begins() {
        let scratch = isolated_repository("commits-beginning-with");
        let repo = scratch.path();
        let first = commit_all(repo, "first");
        let second = commit_all(repo, "second");
        let blob = hash_raw(repo, "blob", b"a blob");
        git(repo)
            .args(["branch", "abcdef1"])
            .output()
            .expect("a branch named like an identifier");
        let none = "1".repeat(40);
        let words = [
            &second.as_str()[..7],
            "0000000",
            "abcdef1",
            &blob.as_str()[..10],
            &none,
            first.as_str(),
        ];
        assert_eq!(
            commits_beginning_with(repo, &words).expect("answers"),
            [
                Some(second.clone()),
                None,
                None,
                None,
                None,
                Some(first.clone())
            ]
        );
        assert!(descends_from(repo, &second, &first).expect("an answer"));
        assert!(descends_from(repo, &first, &first).expect("an answer"));
        assert!(!descends_from(repo, &first, &second).expect("an answer"));
    }

    /// A merge must not look like an ordinary commit. A replace ref cannot hide its second parent,
    /// but a grafts line can. The last assertion shows that the raw object still names both, which
    /// is why a caller that depends on it reads the object.
    #[test]
    fn a_replace_ref_hides_no_parent_from_the_range_and_a_grafts_line_still_does() {
        let scratch = isolated_repository("with-parents");
        let repo = scratch.path();
        write(repo, "a.md", "a\n");
        let base = commit_all(repo, "base");
        write(repo, "b.md", "b\n");
        let side = commit_all(repo, "side");
        git(repo)
            .args(["checkout", "-q", "-b", "trunk", base.as_str()])
            .output()
            .expect("a branch");
        write(repo, "c.md", "c\n");
        let trunk = commit_all(repo, "trunk");
        git(repo)
            .args(["merge", "-q", "--no-edit", "main"])
            .output()
            .expect("a merge");
        let merge = commit_of(repo, "HEAD").expect("the merge");
        let listed = commits_with_parents(repo, &base, &merge).expect("the range");
        assert_eq!(
            listed.last(),
            Some(&(merge.clone(), vec![trunk.clone(), side.clone()]))
        );
        assert_eq!(listed.len(), 3);

        git(repo)
            .args(["replace", "--graft", merge.as_str(), trunk.as_str()])
            .output()
            .expect("a replace graft");
        let listed = commits_with_parents(repo, &base, &merge).expect("the range");
        assert_eq!(
            listed.last().map(|(_, p)| p.len()),
            Some(2),
            "a replace graft"
        );
        git(repo)
            .args(["replace", "-d", merge.as_str()])
            .output()
            .expect("the graft removed");

        std::fs::create_dir_all(repo.join(".git/info")).expect("info");
        std::fs::write(repo.join(".git/info/grafts"), format!("{merge} {trunk}\n"))
            .expect("grafts");
        let listed = commits_with_parents(repo, &base, &merge).expect("the range");
        assert_eq!(
            listed.last().map(|(_, p)| p.len()),
            Some(1),
            "a grafts line hides the second parent, measured"
        );
        assert_eq!(
            crate::read_commit_object(repo, &merge)
                .expect("the merge")
                .parents(),
            [trunk, side],
            "the raw object names both"
        );
    }
    /// A path that begins with `:` looks like a header, and one that begins with a newline must
    /// keep it. The directory and the submodule have status `A` as a file does.
    #[test]
    fn the_additions_of_a_raw_log_are_read_with_every_path_whole() {
        let hex = |n: u8| format!("{n:02x}").repeat(20);
        let zero = "0".repeat(40);
        let raw = format!(
            "{c1}\0\n:000000 100644 {zero} {b1} A\0:odd\0\
             :100644 100644 {b1} {b2} M\0\nlead\0\
             :100644 100644 {b2} {b3} M\0with\nnewline\0\
             {c2}\0\n:120000 100644 {b3} {b4} T\0link\0\
             :100644 000000 {b4} {zero} D\0gone\0\
             :000000 040000 {zero} {b1} A\0dir\0\
             :000000 160000 {zero} {b2} A\0module\0",
            c1 = hex(0xc1),
            c2 = hex(0xc2),
            b1 = hex(1),
            b2 = hex(2),
            b3 = hex(3),
            b4 = hex(4),
        );
        let id = |n: u8| ObjectId::from_hex(&hex(n)).expect("an id");
        assert_eq!(
            log_raw_additions(raw.as_bytes()).expect("the additions"),
            [
                (id(0xc1), id(1), b":odd".to_vec()),
                (id(0xc1), id(2), b"\nlead".to_vec()),
                (id(0xc1), id(3), b"with\nnewline".to_vec()),
                (id(0xc2), id(4), b"link".to_vec()),
            ]
        );
    }

    /// The blob `1` comes back at the same path and commit, and the blob `9` is in the base
    /// already.
    #[test]
    fn the_additions_are_grouped_by_blob_then_path_each_commit_once() {
        let id = |n: u8| ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id");
        let (c1, c2) = (id(0xc1), id(0xc2));
        let additions = vec![
            (c1.clone(), id(1), b"a".to_vec()),
            (c1.clone(), id(2), b"b".to_vec()),
            (c2.clone(), id(1), b"a".to_vec()),
            (c2.clone(), id(1), b"copy".to_vec()),
            (c2.clone(), id(1), b"a".to_vec()),
            (c2.clone(), id(9), b"held".to_vec()),
        ];
        let held = BTreeSet::from([id(9)]);
        let path = |p: &[u8], commits: &[&ObjectId]| AddedPath {
            path: p.to_vec(),
            commits: commits.iter().map(|c| (*c).clone()).collect(),
        };
        assert_eq!(
            grouped(additions, &held),
            [
                AddedBlob {
                    id: id(1),
                    size: 0,
                    paths: vec![path(b"a", &[&c1, &c2]), path(b"copy", &[&c2])],
                },
                AddedBlob {
                    id: id(2),
                    size: 0,
                    paths: vec![path(b"b", &[&c1])],
                },
            ]
        );
    }

    /// A pattern starts at the directory that was asked, and the answer at the top. What comes back
    /// builds the new tree out of the old one.
    #[test]
    fn the_changes_of_a_tree_are_those_a_pattern_matches_and_rebuild_the_tree() {
        let scratch = isolated_repository("tree-changes");
        let repo = scratch.path();
        write(repo, "a.md", "1\n");
        write(repo, "sub/b.md", "1\n");
        write(repo, "sub/c.txt", "1\n");
        let old = commit_all(repo, "old");
        write(repo, "a.md", "2\n");
        write(repo, "sub/deep/d.md", "1\n");
        std::fs::remove_file(repo.join("sub/b.md")).expect("removed");
        std::fs::remove_file(repo.join("sub/c.txt")).expect("removed");
        let new = commit_all(repo, "new");
        let tree = |id| read_commit_object(repo, id).expect("a commit").tree();
        let (old, new) = (tree(&old), tree(&new));
        let paths = |dir: &Path, patterns: &[&str]| -> Vec<String> {
            let patterns: Vec<String> = patterns.iter().map(ToString::to_string).collect();
            tree_changes(dir, &old, &new, &patterns)
                .expect("changes")
                .iter()
                .map(|change| match change {
                    TreeChange::Put { path, .. } => format!("+{}", String::from_utf8_lossy(path)),
                    TreeChange::Remove { path } => format!("-{}", String::from_utf8_lossy(path)),
                })
                .collect()
        };
        let sub = repo.join("sub");
        assert_eq!(
            paths(repo, &["*.md"]),
            ["+a.md", "-sub/b.md", "+sub/deep/d.md"]
        );
        assert_eq!(paths(&sub, &["*.md"]), ["-sub/b.md", "+sub/deep/d.md"]);
        assert_eq!(paths(repo, &["*.md", ":(exclude)sub"]), ["+a.md"]);
        let all = tree_changes(repo, &old, &new, &[]).expect("changes");
        assert_eq!(all.len(), 4);
        assert_eq!(write_tree(repo, Some(&old), &all).expect("a tree"), new);
        tree_changes(repo, &old, &new, &[String::new()]).expect_err("an empty pattern");
    }

    /// With `diff.renameLimit` this low, git would report no move of an edited file and exit 0.
    #[test]
    fn a_move_is_found_whatever_limit_is_configured() {
        let scratch = isolated_repository("renames");
        let repo = scratch.path();
        git(repo)
            .args(["config", "diff.renameLimit", "1"])
            .output()
            .expect("configured");
        let text = |n: usize| -> String { (0..20).map(|l| format!("{n} {l}\n")).collect() };
        for n in 0..3 {
            write(repo, &format!("old{n}"), &text(n));
        }
        let old = commit_all(repo, "old");
        for n in 0..3 {
            std::fs::remove_file(repo.join(format!("old{n}"))).expect("removed");
            write(repo, &format!("new{n}"), &format!("{}more\n", text(n)));
        }
        let new = commit_all(repo, "new");
        let tree = |id| read_commit_object(repo, id).expect("a commit").tree();
        let moved = renames(repo, &tree(&old), &tree(&new), false).expect("moves");
        let pair = |n| {
            (
                format!("old{n}").into_bytes(),
                format!("new{n}").into_bytes(),
            )
        };
        assert_eq!(moved, [pair(0), pair(1), pair(2)]);

        // A pointer stays under the old name, so git sees a copy.
        write(repo, "new0", "see moved\n");
        write(repo, "moved", &format!("{}more\n", text(0)));
        let pointer = commit_all(repo, "pointer");
        let found = |copies| renames(repo, &tree(&new), &tree(&pointer), copies).expect("moves");
        assert_eq!(found(true), [(b"new0".to_vec(), b"moved".to_vec())]);
        assert!(found(false).is_empty());
    }

    /// Without the option git prints nothing here. A prune then took the commit for an empty one.
    #[test]
    fn a_submodule_that_moves_is_a_change_though_gitmodules_ignores_it() {
        let scratch = isolated_repository("submodule");
        let repo = scratch.path();
        write(
            repo,
            ".gitmodules",
            "[submodule \"lib\"]\n\tpath = lib\n\turl = ./lib\n\tignore = all\n",
        );
        let base = commit_all(repo, "base");
        let base_tree = read_commit_object(repo, &base).expect("a commit").tree();
        let with = |id: &ObjectId| {
            let put = TreeChange::Put {
                path: b"lib".to_vec(),
                mode: "160000".to_string(),
                id: id.clone(),
            };
            write_tree(repo, Some(&base_tree), &[put]).expect("a tree")
        };
        let one = with(&base);
        let two = with(&commit_all(repo, "another"));
        assert_eq!(changed_paths(repo, &one, &two).expect("paths"), [b"lib"]);
        assert_eq!(
            tree_changes(repo, &one, &two, &[]).expect("changes").len(),
            1
        );
    }
}
