//! What git says of the history of commits: the dates of a listing's last change, the revisions
//! of a range, the paths a commit and the work tree differ by, a commit's message, the merge base
//! of two commits, the blobs a range adds, the commits of a range with their parents, and the
//! commits only one tip reaches.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.

#[cfg(doc)]
use crate::invocation::Invocation;
use crate::invocation::{git, nul_separated};
use crate::objects::{printed_id, ObjectId};
use crate::repository::commit_of;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// When each file under `dirs` last changed, as `git` reports it, keyed by project-relative
/// path.
///
/// **One process for the whole listing**: a `git log` per entry costs a process per row. An
/// empty map is what a tree with no history produces, and the caller prints a placeholder
/// rather than failing — this column is convenience, and the hard git dependency belongs to the
/// walk rather than to a listing.
pub fn last_changed(root: &Path, dirs: &[PathBuf]) -> BTreeMap<PathBuf, String> {
    if dirs.is_empty() {
        return BTreeMap::new();
    }
    let invocation = git(root)
        // `--relative` because the names are matched against project-relative paths, and a
        // project that is a subdirectory of its repository would otherwise get
        // repository-relative ones back and match nothing at all.
        .args(["log", "--format=%cs", "--name-only", "--relative", "--"])
        .args(dirs);
    let Ok(out) = invocation.output() else {
        return BTreeMap::new();
    };
    parse_log(&String::from_utf8_lossy(&out))
}

/// The log as a map from path to the date of its newest commit.
///
/// The two line kinds are told apart by shape: `%cs` is a bare `YYYY-MM-DD`, which no path can
/// be, so the log needs no second format field and no separator to parse.
fn parse_log(text: &str) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut date: Option<&str> = None;
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        if is_date(line) {
            date = Some(line);
            continue;
        }
        let Some(date) = date else { continue };
        // The log is newest first, so the first mention of a path is its last change.
        out.entry(PathBuf::from(line))
            .or_insert_with(|| date.to_string());
    }
    out
}

fn is_date(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

/// The commits a range names, oldest first.
///
/// **Topological order, not date order.** `--reverse` alone reverses git's default
/// reverse-chronological listing, and a commit whose recorded date precedes its parent's — a
/// rebase across a clock skew produces one — then lands before the commit it descends from.
/// The per-commit check reuses the previous model as the next commit's parent tree, so an
/// order that is not the parent chain would resolve a message against the wrong tree.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git rev-list` fails, as on a range that names a revision
/// git does not know, as [`Invocation::output`] says.
pub fn rev_list(root: &Path, range: &str) -> io::Result<Vec<String>> {
    let out = git(root)
        .args(["rev-list", "--reverse", "--topo-order", range])
        .output()?;
    Ok(String::from_utf8_lossy(&out)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// The paths under `root` that one commit and the work tree differ by, relative to `root`, sorted,
/// each once: every path whose content, mode or presence differs between the commit's tree and the
/// work tree, a deleted path and a path staged and never committed included, and every untracked
/// path git does not ignore.
///
/// `commit` is any revision [`commit_of`] resolves. A rename is its two paths, the old and the new,
/// whether git would pair them or not. Needs `git` 2.30 or newer, as [`commit_of`] does.
///
/// # Errors
///
/// [`commit_of`]'s `Err` is this function's; a failure of git asked what changed is an `Err`
/// carrying git's reason too, per `design@git@failed-git-is-an-error`, since a caller that marks
/// what changed reads an empty answer as nothing changed.
pub fn paths_changed_since(root: &Path, commit: &str) -> io::Result<Vec<PathBuf>> {
    // Resolved first, to one commit: `git diff` reads `A..B` as a diff between two commits and a
    // tree as a tree, either of which would answer another question with no error.
    let sha = commit_of(root, commit)?;
    // `--no-renames`, so a rename is its two paths whatever `diff.renames` says; `--relative`, so
    // a project in a subdirectory of its repository gets its own paths, relative to it. Without a
    // second revision `git diff` compares the commit with the work tree, for the paths the index
    // holds; the untracked paths are `ls-files --others`, which the diff never lists, without
    // those the ignore rules cover.
    let mut out = git(root)
        .args(["diff", "--name-only", "-z", "--no-renames", "--relative"])
        .args([sha.as_str(), "--"])
        .paths()?;
    out.extend(
        git(root)
            .args(["ls-files", "-z", "--others", "--exclude-standard"])
            .paths()?,
    );
    out.sort();
    out.dedup();
    Ok(out)
}

/// One commit's message, subject line and body, exactly as it was written.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git log` fails, as for a `sha` that names no revision,
/// as [`Invocation::output`] says.
pub fn commit_message(root: &Path, sha: &str) -> io::Result<String> {
    let out = git(root).args(["log", "-1", "--format=%B", sha]).output()?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The merge base of `a` and `b`, the best common ancestor `git merge-base` names; `None` where
/// they have none, which git tells by its exit code 1, as for histories with no common commit, or
/// a shallow clone cut above it.
///
/// # Errors
///
/// Any other failure of git, with git's reason, as [`Invocation::output`] says: never read as no
/// merge base.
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

/// One blob a range adds, with its size in bytes and each path it is added under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedBlob {
    /// The blob.
    pub id: ObjectId,
    /// Its size in bytes.
    pub size: u64,
    /// Each path a commit of the range writes the blob at, in the order the range first does so.
    pub paths: Vec<AddedPath>,
}

/// One path a blob is added under, and the commits of the range that write it there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddedPath {
    /// The path from the repository's top, git's bytes, `/` between segments, per
    /// `design@git@a-path-is-bytes`.
    pub path: Vec<u8>,
    /// Each commit that writes the blob at the path, oldest first.
    pub commits: Vec<ObjectId>,
}

/// Every blob the commits of `base..head` write, which `base`'s tree does not hold, each with its
/// size and every path a commit writes it at, with the commits that do: added, or changed to it.
///
/// **Read per commit, by `git log --raw`**, along the first parent, each commit compared with its
/// first parent, a merge included: a blob copied to a second path, then deleted at the first, is
/// reported under both paths. `git rev-list --objects` would name it once, under one path, with no
/// commit. A gitlink is no blob and is not reported; a symbolic link's target is. `log.*` and
/// `diff.*` configuration reach nothing here: the signature lines are turned off, a merge is
/// compared with its first parent whatever `log.diffMerges` says, and renames, which would hide
/// the path a blob is added under, are not detected. Run from the repository's top, or from any
/// directory of it, whatever `diff.relative` says: every path is named from the top. Blobs come in
/// the order the range first writes them, oldest first.
///
/// **Read with `--no-replace-objects`**, every one of its reads, as [`crate::read_commit_object`] is: the
/// list names the stored objects, the base's tree, the range's commits and trees and the blobs'
/// sizes, which a rewrite reads and replaces raw, never the objects a replace ref puts in their
/// place.
///
/// # Errors
///
/// git fails, with git's reason, as [`Invocation::output`] says, or prints a record this cannot
/// read; never an empty list.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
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
            // Not `-m`, which takes its format from `log.diffMerges`: under `combined`,
            // `dense-combined`, `remerge` or `off`, measured with git 2.53.0, it prints no record
            // of what a merge brings along its first parent. Git 2.31 added the option, by its
            // release notes, below the floor of `design@git@git-floor-for-commit-trees`.
            "--diff-merges=first-parent",
            // `diff.relative`, which git 2.28 added, would name paths from the working directory
            // and drop the others, measured with git 2.53.0.
            "--no-relative",
            "--reverse",
            "--format=%H",
        ])
        .args([format!("{base}..{head}"), "--".to_string()])
        .output()?;
    let mut blobs: Vec<AddedBlob> = Vec::new();
    for (commit, id, path) in log_raw_additions(&raw)? {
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

/// The additions of `git log --raw -z --format=%H` output: each commit, the blob it writes and the
/// path, for each record whose destination is a blob, added, modified or changed in type to it.
///
/// Each commit prints its id, then each record as a header, `:<src mode> <dst mode> <src id> <dst
/// id> <status>`, and its path, each field ended by a NUL; a newline opens the records of a commit
/// that has any. The path is taken by its position after its header, so a path that opens with
/// `:` or holds a newline is read whole.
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

/// The commits of `base..head`, oldest first along the parent chain, each with the parents
/// `git --no-replace-objects rev-list --parents` names.
///
/// A replace ref hides no parent here, but a `.git/info/grafts` line still does, measured with git
/// 2.53.0, so a caller that must know a commit is no merge reads its parents from
/// [`crate::read_commit_object`].
///
/// # Errors
///
/// git fails, with git's reason, as [`Invocation::output`] says, or prints a line this cannot
/// read; never an empty list.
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

/// The commits `tip` reaches that no ref outside `excluded_prefix` reaches, nor any worktree's
/// HEAD: `git rev-list <tip> --not --exclude=<excluded_prefix>* --all`, every commit's parents read
/// from its stored object.
///
/// `excluded_prefix` is a part of a full ref name, such as `refs/klarch-history/`; the `*` matches
/// across `/`, measured with git 2.53.0, so every ref under it is excluded from the holders. A
/// ref's reflog holds nothing here, nor a grafts file, nor a replacement a replace ref names in
/// place of an object; a replace ref is a ref, so the commits its own object reaches are held. An
/// empty answer means another ref holds every commit `tip` reaches. `tip` is a commit: a blob
/// reaches no commit, and an annotated tag is peeled, so a caller that must tell another holder
/// from no commit at all reads the type first, as [`crate::list_refs`] gives it.
///
/// # Errors
///
/// - `excluded_prefix` does not open with `refs/`, before git runs;
/// - git fails, with git's reason, as [`Invocation::output`] says: never an empty list, which
///   would read as a tip whose commits another ref holds.
pub fn commits_only_reached_by(
    root: &Path,
    tip: &ObjectId,
    excluded_prefix: &str,
) -> io::Result<Vec<ObjectId>> {
    if !excluded_prefix.starts_with("refs/") {
        return Err(io::Error::other(format!(
            "`{excluded_prefix}` is no part of a full ref name: a ref is named from `refs/`"
        )));
    }
    // `--no-replace-objects` reads each commit's stored parents, as `commits_with_parents` does;
    // it leaves a grafts file honoured, measured with git 2.53.0, and `GIT_GRAFT_FILE` naming an
    // empty file disables that file, measured with the same git: a commit only a grafts line
    // makes reachable is then no other ref's.
    let out = git(root)
        .env("GIT_GRAFT_FILE", "/dev/null")
        .args(["--no-replace-objects", "rev-list", tip.as_str(), "--not"])
        .args([format!("--exclude={excluded_prefix}*"), "--all".to_string()])
        .args(["--"])
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|id| printed_id(id.as_bytes(), "`git rev-list`"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{
        commit_all, hash_raw, isolated_repository, scratch_repository, write,
    };
    use crate::objects::{write_tree, TreeChange};
    use crate::repository::rev_parse;
    use crate::snapshot::{blobs, snapshot_entries, Source};

    #[test]
    fn the_log_names_paths_relative_to_the_project_and_not_to_the_repository() {
        // A project vendored as a subdirectory of its repository is the case: without
        // `--relative` git answers with repository-relative names, which match no
        // project-relative key and leave every row's last-change column empty.
        let scratch =
            tempfile::TempDir::with_prefix("klarch-git-log-").expect("a scratch directory");
        let repo = scratch.path();
        let project = repo.join("nested");
        std::fs::create_dir_all(project.join("notes")).expect("a nested project");
        std::fs::write(project.join("notes/a.md"), "# A\n").expect("a document");
        git(repo)
            .args(["init", "-q"])
            .output()
            .expect("a repository");
        git(repo)
            .args(["add", "-A"])
            .output()
            .expect("the document staged");
        git(repo)
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "one",
            ])
            .output()
            .expect("a commit, which a log needs");

        let found = last_changed(&project, &[PathBuf::from("notes")]);
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            vec![&PathBuf::from("notes/a.md")],
            "project-relative, not `nested/notes/a.md`"
        );
    }

    #[test]
    fn the_log_maps_each_path_to_its_newest_commit_and_ignores_what_precedes_a_date() {
        // Newest first, so the first mention of a path wins; a name before any date belongs to
        // no commit and is dropped rather than attributed to the next one.
        let log = "docs/orphan.md\n2026-01-02\n\ndocs/a.md\ndocs/b.md\n\n\
                   2026-01-01\n\ndocs/a.md\ndocs/c.md\n";
        let found = parse_log(log);
        assert_eq!(
            found.get(Path::new("docs/a.md")).map(String::as_str),
            Some("2026-01-02")
        );
        assert_eq!(
            found.get(Path::new("docs/b.md")).map(String::as_str),
            Some("2026-01-02")
        );
        assert_eq!(
            found.get(Path::new("docs/c.md")).map(String::as_str),
            Some("2026-01-01")
        );
        assert_eq!(found.get(Path::new("docs/orphan.md")), None);
        assert!(parse_log("").is_empty());
    }

    /// The claim: a commit's message comes back as it was written, and the walk over a range
    /// follows the parent chain.
    ///
    /// The order matters because the previous commit's model is reused as the next one's
    /// parent tree: an order that is not the chain resolves a message against the wrong tree.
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
            shas.push(rev_parse(repo, "HEAD").expect("the new head"));
        }
        let walked = rev_list(repo, &format!("{}..HEAD", shas[0])).expect("a range");
        assert_eq!(walked, shas[1..], "oldest first, along the parent chain");
        let message = commit_message(repo, &shas[1]).expect("a message");
        assert!(message.starts_with("the second\n\nA body."), "{message:?}");
        assert_eq!(rev_parse(repo, "nowhere-at-all"), None);
        assert_eq!(
            rev_parse(repo, &format!("{}^", shas[0])),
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

    /// The claim: the paths changed since a commit are the project's, relative to it, in a
    /// project that is a subdirectory of its repository: a file a later commit changed, a rename's
    /// two paths, a deleted path and an untracked file, and not an untracked file the ignore rules
    /// cover, nor a change of the repository outside the project. Mutations checked, in
    /// `paths_changed_since`: `"--relative"` removed, which names repository-relative paths and
    /// the sibling's change; `"--no-renames"` removed, which pairs the rename into its new path
    /// alone; and `"--exclude-standard"` removed, which lists the ignored file; each caught.
    #[test]
    fn the_paths_changed_since_a_commit_are_the_project_s_own() {
        let scratch = scratch_repository("since");
        let repo = scratch.path();
        let project = repo.join("proj");
        write(&project, "a.md", "# A\n");
        write(&project, "b.md", "# B, renamed later\n");
        write(&project, "gone.md", "# Gone\n");
        write(&project, ".gitignore", "ignored.md\n");
        write(repo, "other/o.md", "# Other\n");
        git(repo).args(["add", "-A"]).output().expect("staged");
        git(repo)
            .args(["commit", "-qm", "the base"])
            .output()
            .expect("a commit");
        let base = commit_of(repo, "HEAD").expect("the base");
        write(&project, "a.md", "# A, changed by a later commit\n");
        git(repo)
            .args(["commit", "-qam", "later"])
            .output()
            .expect("a commit");
        git(&project)
            .args(["mv", "b.md", "c.md"])
            .output()
            .expect("a rename");
        std::fs::remove_file(project.join("gone.md")).expect("a deletion");
        write(&project, "new.md", "# New\n");
        write(&project, "ignored.md", "# Ignored\n");
        write(repo, "other/o.md", "# Other, changed\n");
        assert_eq!(
            paths_changed_since(&project, &base).expect("a listing"),
            ["a.md", "b.md", "c.md", "gone.md", "new.md"].map(PathBuf::from)
        );
    }

    /// The claim (C14, `git`'s part): the blobs a range adds are each blob its commits write that
    /// the base's tree does not hold, under every path a commit writes it at, with those commits,
    /// read per commit: a blob added as `big1`, copied to `big2`, then deleted at `big1`, is
    /// reported under both paths; a blob the base holds, copied to a new path, is not reported;
    /// sizes are the blobs'. `rev-list --objects`, measured again here, names that blob once,
    /// under `big2` alone. Mutations checked, in `added_blobs`: `format!("{base}..{head}")` made
    /// `format!("{head}")`, which reports a blob of a commit before the base; and the
    /// `held.contains(&id)` skip removed, which reports the base's blob under its copy; each
    /// caught.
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

    /// A commit of `tree` with `parents`, its dates `seconds`, written raw.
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

    /// The claim (C14, `git`'s part, under the configuration a user may set): the blobs a range
    /// adds include a type change's blob and a renamed blob's new path; a merge's blobs are
    /// reported once, against the merge, from its first parent, whatever `log.diffMerges` says;
    /// a gitlink is not reported; and every path is named from the top when run from a
    /// subdirectory under `diff.relative`. Mutations checked, in `added_blobs`:
    /// `"--diff-merges=first-parent",` made `"-m",`, which prints no record of the merge under
    /// `log.diffMerges=combined`; `"--no-relative",` removed, which drops the paths outside the
    /// working directory; `"--first-parent",` removed, which reports the side commit too;
    /// `"--no-renames",` removed, which drops the renamed path; and in `log_raw_additions`,
    /// `"A" | "M" | "T"` made `"A" | "M"`, which drops the type change, and `"" | "40000" |
    /// "160000"` made `"" | "40000"`, which reports the gitlink; each caught.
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

    /// The claim: the blobs a range adds are read from the stored objects, whatever a replace ref
    /// says: a replace ref on the base, on a commit of the range and on a blob of the range
    /// changes neither the blobs, their paths, their commits nor their sizes. Mutations checked,
    /// in `added_blobs`: `"--no-replace-objects",` removed from the `ls-tree` of the base, which
    /// drops a blob the replacement base holds; from the `log`, which reads the replacement
    /// commit's tree; and from the `cat-file --batch-check`, which gives the replacement blob's
    /// size; each caught.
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

    /// The claim: the commits of a range come oldest first along the parent chain where a
    /// commit's date precedes its parent's, which git's date order would list before its parent.
    /// Mutation checked, in `commits_with_parents`: `"--topo-order",` removed; caught.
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
    }

    /// The claim: the merge base of two commits is `Some`, and `None` where their histories have
    /// no common commit, while a failure of git is an `Err`. Mutation checked, in `merge_base`:
    /// `.accept(1)` removed, which reads no merge base as a failure; caught.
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

    /// The claim: the commits of a range come oldest first with the parents the objects name
    /// through a replace ref, while a `.git/info/grafts` line still hides a merge's second parent
    /// from them, measured again here on the git of the machine: the trap that makes a caller read
    /// a merge from the raw object. Mutation checked, in `commits_with_parents`:
    /// `"--no-replace-objects",` removed, which the replace case sees as one parent; caught.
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
        let merge = ObjectId::from_hex(&merge).expect("an id");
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

    /// The claim: the commits only a tip reaches are those no ref outside the excluded prefix, and
    /// no HEAD, reaches; a second ref under the prefix at the same commits holds nothing; a tag, a
    /// remote-tracking ref, the stash and a detached HEAD each hold, alone, what they reach (B8 of
    /// the adversarial review of `backups`); a commit a grafts line alone makes reachable is held
    /// by none (B3), and a commit replaced by another is read with its stored parents. Mutations
    /// checked, in `commits_only_reached_by`: `format!("--exclude={excluded_prefix}*")` made
    /// `format!("--exclude={excluded_prefix}none/*")`, which counts the refs under the prefix
    /// among the holders; `"--all".to_string()` made `"--branches".to_string()`;
    /// `.env("GIT_GRAFT_FILE", "/dev/null")` removed; and `"--no-replace-objects", ` removed;
    /// each caught.
    #[test]
    fn the_commits_only_a_tip_reaches_are_those_no_other_ref_holds() {
        let scratch = isolated_repository("only-reached");
        let repo = scratch.path();
        write(repo, "a.md", "a\n");
        let first = commit_all(repo, "first");
        write(repo, "a.md", "b\n");
        let second = commit_all(repo, "second");
        write(repo, "a.md", "c\n");
        let third = commit_all(repo, "third");
        git(repo)
            .args(["reset", "-q", "--hard", first.as_str()])
            .output()
            .expect("main moved back");
        let prefix = "refs/klarch-test/";
        for (name, at) in [("a", &third), ("b", &third), ("c", &first)] {
            crate::create_ref(repo, &format!("{prefix}reword/main/{name}"), at).expect("a ref");
        }
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            [third.clone(), second.clone()]
        );
        assert!(commits_only_reached_by(repo, &first, prefix)
            .expect("held")
            .is_empty());
        assert!(commits_only_reached_by(repo, &third, "klarch-test/").is_err());

        // Each holder alone: the commits `third` reaches are held while it is there, then the
        // holder is removed.
        let held_by = |make: &[&str], unmake: &[&str]| {
            git(repo).args(make).output().expect("a holder");
            let unheld = commits_only_reached_by(repo, &third, prefix).expect("the commits");
            git(repo).args(unmake).output().expect("the holder removed");
            unheld
        };
        for (make, unmake) in [
            (
                vec!["tag", "kept", third.as_str()],
                vec!["tag", "-d", "kept"],
            ),
            (
                vec!["update-ref", "refs/remotes/origin/main", third.as_str()],
                vec!["update-ref", "-d", "refs/remotes/origin/main"],
            ),
            (
                vec!["update-ref", "refs/stash", third.as_str()],
                vec!["update-ref", "-d", "refs/stash"],
            ),
            (
                vec!["checkout", "-q", "--detach", third.as_str()],
                vec!["checkout", "-q", "main"],
            ),
        ] {
            assert_eq!(held_by(&make, &unmake), [], "{make:?}");
        }
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            [third.clone(), second.clone()]
        );

        // A grafts line that gives `first`, which `main` holds, `third` as its parent.
        let grafts = repo.join(".git/info/grafts");
        std::fs::create_dir_all(grafts.parent().expect("a parent")).expect("info");
        std::fs::write(&grafts, format!("{first} {third}\n")).expect("a grafts file");
        let grafted = commits_only_reached_by(repo, &third, prefix);
        std::fs::remove_file(&grafts).expect("the grafts file removed");
        assert_eq!(
            grafted.expect("the commits"),
            [third.clone(), second.clone()]
        );

        // `third` replaced by `first`: its stored parent `second` is still read.
        git(repo)
            .args(["replace", third.as_str(), first.as_str()])
            .output()
            .expect("a replace ref");
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            [third.clone(), second.clone()]
        );
    }

    #[test]
    fn a_date_is_told_from_a_path_by_its_shape_alone() {
        assert!(is_date("2026-01-02"));
        assert!(!is_date("2026-1-2"));
        assert!(!is_date("docs/a.md"));
        assert!(!is_date("2026-01-022"));
        assert!(!is_date("abcd-ef-gh"));
    }
}
