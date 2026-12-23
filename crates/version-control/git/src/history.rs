//! What git says of the history of commits: the dates of a listing's last change, the revisions
//! of a range, the paths a commit and the work tree differ by, a commit's message, the merge base
//! of two commits, the blobs a range adds, the commits of a range with their parents, the
//! commits only one tip reaches, and the paths two trees differ by with the patch-id of their
//! difference.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.

#[cfg(doc)]
use crate::invocation::Invocation;
use crate::invocation::{git, nul_separated};
use crate::objects::{printed_id, read_commit_object, ObjectId};
use crate::refs::ListedRef;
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

/// One commit's message, subject line and body, as its stored object holds it: every byte after
/// the blank line that ends its headers, read by [`read_commit_object`], so neither a configuration
/// of `git log` nor a replace ref reaches it, such as `log.showSignature`, which prints a signature's verification
/// before the message, or `i18n.logOutputEncoding`, which transcodes it. Bytes that are no UTF-8,
/// as a message under an `encoding` header other than UTF-8 holds, are each replaced by U+FFFD;
/// git adds no newline.
///
/// # Errors
///
/// - `sha` is no full object name, before git runs;
/// - git fails, as for a `sha` that names no commit, with git's reason, as [`Invocation::output`]
///   says, or the object is no commit.
pub fn commit_message(root: &Path, sha: &str) -> io::Result<String> {
    let id = ObjectId::from_hex(sha)
        .ok_or_else(|| io::Error::other(format!("`{sha}` is no full object name")))?;
    let object = read_commit_object(root, &id)?;
    Ok(String::from_utf8_lossy(object.message()).into_owned())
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

/// The commits of the branch of `tip` over `base`, `merge-base(<base>, <tip>)..<tip>`, oldest
/// first, as [`rev_list`] lists them; `None` where `base` and `tip` have no merge base, as
/// [`merge_base`] says. One operation in git's terms, per
/// `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`: what a tool does with the branch,
/// such as refusing a citation of one of its commits, is the tool's.
///
/// # Errors
///
/// Any failure of git, with git's reason, as [`merge_base`] and [`rev_list`] say: never read as an
/// empty branch.
pub fn branch_commits(
    root: &Path,
    base: &ObjectId,
    tip: &ObjectId,
) -> io::Result<Option<Vec<String>>> {
    let Some(start) = merge_base(root, base, tip)? else {
        return Ok(None);
    };
    rev_list(root, &format!("{}..{}", start.as_str(), tip.as_str())).map(Some)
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
/// commit: with git 2.53.0, a blob added as `big1`, copied to `big2`, then `big1` deleted, is named
/// once, under `big2`, which `a_copied_blob_is_reported_under_both_paths_the_deleted_one_dead` of
/// `path@testing@tests/history.rs` shows, its mutant reading `rev-list --objects` caught. A gitlink is no blob and is not reported; a symbolic link's target is. `log.*` and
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

/// `additions`, each commit with the blob it writes and the path, grouped by blob in the order
/// first met, each blob's paths in that order, each path's commits once, in the order met; a blob
/// `held` names, which the base holds, is left out. The sizes are left at 0 for the caller.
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

/// The diff options every comparison of two trees here passes, so no configuration changes what
/// it reads: no rename or copy detection, which would hide a path behind another, and which
/// `diff-tree` makes only when an option asks for it; every path from
/// the top, whatever `diff.relative` says; no external diff and no text conversion.
const TREE_DIFF: [&str; 5] = [
    "-r",
    "--no-renames",
    "--no-relative",
    "--no-ext-diff",
    "--no-textconv",
];

/// The paths at which the trees `from` and `to` differ, from the repository's top, git's bytes,
/// in git's order, each once: a file added, removed or changed, its mode included; a rename is a
/// removal and an addition. Empty where the trees are equal.
///
/// # Errors
///
/// git fails, with git's reason, as [`Invocation::output`] says: never an empty list.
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

/// The patch-id of the difference from the tree `from` to the tree `to`, as
/// `git patch-id --stable` reads the patch `git diff-tree -p -U0` prints: equal for two differences
/// that make the same change, whatever the lines it sits at, the lines around it and the order of
/// its files; `None` where the trees are equal, which make no patch. The patch holds no line of
/// context, since `patch-id` hashes every line of a hunk, so a change carried next to another
/// commit's change would otherwise take another patch-id.
///
/// # Errors
///
/// git fails, with git's reason, as [`Invocation::output`] says, or `patch-id` prints a line this
/// cannot read.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, the patch, as
/// [`Invocation::output`] says.
pub fn patch_id(root: &Path, from: &ObjectId, to: &ObjectId) -> io::Result<Option<String>> {
    let patch = git(root)
        .args(["diff-tree", "-p", "-U0", "--full-index", "--no-color"])
        .args(TREE_DIFF)
        .args([from.as_str(), to.as_str(), "--"])
        .output()?;
    if patch.is_empty() {
        return Ok(None);
    }
    let out = git(root)
        .args(["patch-id", "--stable"])
        .stdin(patch)
        .output()?;
    let text = String::from_utf8_lossy(&out);
    match text.split_whitespace().next() {
        Some(id) if id.len() >= 40 && id.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Ok(Some(id.to_string()))
        }
        _ => Err(io::Error::other(format!(
            "`git patch-id` printed `{}`, which holds no patch-id",
            text.trim()
        ))),
    }
}

/// The commits `tip` reaches that no holder reaches, every commit's parents read from its stored
/// object. A holder is a ref, or a HEAD, whose own name and the end of whose chain of symbolic
/// refs both lie outside `excluded_prefix`: every ref outside the prefix that is not a symbolic
/// ref, every symbolic ref there whose chain ends outside it, and the HEAD of every worktree, a
/// bare repository's HEAD included, that is detached or whose chain ends outside it, and whose
/// record `git worktree list --porcelain` does not mark `prunable`. A worktree git marks prunable,
/// its directory gone, holds nothing: `git worktree prune` removes its record with its HEAD, so
/// what that HEAD alone held would be held by nothing after. A locked worktree whose directory is
/// gone is not marked prunable, and its HEAD holds.
///
/// `excluded_prefix` is a part of a full ref name, such as `refs/klarch-history/`. A ref or a HEAD
/// whose chain of symbolic refs ends under it holds nothing, as a ref under it holds nothing: it
/// reaches the commits through a ref under the prefix, so a caller that deletes that ref leaves the
/// symbolic ref dangling and the commits reached by nothing. A ref's reflog holds nothing here, nor
/// a grafts file, nor a replacement a replace ref names in place of an object; a replace ref is a
/// ref, so the commits its own object reaches are held. An empty answer means a holder reaches
/// every commit `tip` reaches. `tip` is a commit: a blob reaches no commit, and an annotated tag is
/// peeled, so a caller that must tell a holder from no commit at all reads the type first, as
/// [`crate::list_refs`] gives it.
///
/// # Errors
///
/// - `excluded_prefix` does not open with `refs/`, before git runs;
/// - git fails, listing the refs or the worktrees or walking the commits, with git's reason, as
///   [`Invocation::output`] says, or prints a line this cannot read: never an empty list, which
///   would read as a tip whose commits a holder reaches.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, the holders, as
/// [`Invocation::output`] says.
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
    let refs = crate::list_refs(root, "refs/")?;
    let heads = worktree_heads(root)?;
    let mut input = format!("{tip}\n");
    for holder in holders(&refs, &heads, excluded_prefix) {
        input.push_str(&format!("^{holder}\n"));
    }
    // The holders are named on stdin, one `^<id>` a line, rather than as arguments, since a
    // repository can hold more refs than a command line takes. `--no-replace-objects` reads each
    // commit's stored parents, as `commits_with_parents` does; it leaves a grafts file honoured,
    // measured with git 2.53.0, and `GIT_GRAFT_FILE` naming the null device disables that file,
    // measured with the same git: a commit only a grafts line makes reachable is then held by no
    // holder. On Windows git is taken to read `/dev/null` as the null device, an assumption the
    // grafts case of `the_commits_only_a_tip_reaches_are_those_no_holder_reaches` measures there,
    // since the gates run on Windows in `path@knowledge-architect@.github/workflows/platforms.yml`.
    let out = git(root)
        .env("GIT_GRAFT_FILE", "/dev/null")
        .args(["--no-replace-objects", "rev-list", "--stdin"])
        .stdin(input.into_bytes())
        .output()?;
    String::from_utf8_lossy(&out)
        .lines()
        .filter(|l| !l.is_empty())
        .map(|id| printed_id(id.as_bytes(), "`git rev-list`"))
        .collect()
}

/// One worktree's HEAD, as `git worktree list --porcelain -z` names it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum WorktreeHead {
    /// HEAD names a commit, `branch` the end of its chain of symbolic refs, or `None` where it is
    /// detached.
    At {
        commit: ObjectId,
        branch: Option<String>,
    },
    /// HEAD is on a branch with no commit yet, which holds nothing.
    Unborn,
    /// The main worktree of a bare repository, for which the listing names no HEAD.
    Bare,
}

/// The HEAD of every worktree of the repository `root` lies in, a bare repository's read by the
/// name `main-worktree/HEAD`, which git resolves to the main worktree's HEAD from any worktree.
fn worktree_heads(root: &Path) -> io::Result<Vec<WorktreeHead>> {
    let out = git(root)
        .args(["worktree", "list", "--porcelain", "-z"])
        .output()?;
    let mut heads = Vec::new();
    for head in parse_worktree_heads(&out)? {
        if head != WorktreeHead::Bare {
            heads.push(head);
            continue;
        }
        // `symbolic-ref -q` prints the end of the chain and exits 1 for a detached HEAD;
        // `rev-parse -q --verify` prints nothing and exits 1 for an unborn one.
        let (code, branch) = git(root)
            .args(["symbolic-ref", "-q", "main-worktree/HEAD"])
            .accept(1)
            .code_and_output()?;
        let branch = (code == 0).then(|| String::from_utf8_lossy(&branch).trim().to_string());
        let (code, commit) = git(root)
            .args(["rev-parse", "-q", "--verify", "main-worktree/HEAD"])
            .accept(1)
            .code_and_output()?;
        heads.push(if code == 0 {
            WorktreeHead::At {
                commit: printed_id(&commit, "`git rev-parse main-worktree/HEAD`")?,
                branch,
            }
        } else {
            WorktreeHead::Unborn
        });
    }
    Ok(heads)
}

/// The HEADs `git worktree list --porcelain -z` prints in `out`: one record per worktree, its
/// fields each ended by a NUL, the record by one more. A `HEAD <id>` field names its commit, all
/// zeros for an unborn branch; a `branch <ref>` field the end of HEAD's chain of symbolic refs,
/// measured with git 2.53.0 over a chain of two; `detached` a detached HEAD; `bare` the main
/// worktree of a bare repository, which carries no `HEAD` field. A record carrying a `prunable`
/// field, `prunable <reason>`, is left out, as [`commits_only_reached_by`] says: measured with git
/// 2.53.0, a linked worktree whose directory was removed carries `prunable gitdir file points to
/// non-existent location`, and one locked before its directory was removed carries `locked` and
/// no `prunable`.
fn parse_worktree_heads(out: &[u8]) -> io::Result<Vec<WorktreeHead>> {
    let mut heads = Vec::new();
    for record in out
        .split(|b| *b == 0)
        .collect::<Vec<_>>()
        .split(|f| f.is_empty())
    {
        if record.is_empty() {
            continue;
        }
        let mut commit = None;
        let mut branch = None;
        let mut bare = false;
        let mut prunable = false;
        for field in record {
            if let Some(id) = field.strip_prefix(b"HEAD ") {
                commit = Some(printed_id(id, "`git worktree list`")?);
            } else if let Some(name) = field.strip_prefix(b"branch ") {
                branch = Some(String::from_utf8_lossy(name).into_owned());
            } else if *field == b"bare" {
                bare = true;
            } else if *field == b"prunable" || field.starts_with(b"prunable ") {
                prunable = true;
            }
        }
        if prunable {
            continue;
        }
        heads.push(match commit {
            _ if bare => WorktreeHead::Bare,
            Some(id) if id.as_str().bytes().all(|b| b == b'0') => WorktreeHead::Unborn,
            Some(commit) => WorktreeHead::At { commit, branch },
            None => {
                return Err(io::Error::other(
                    "`git worktree list` printed a worktree with no HEAD and that is not bare",
                ))
            }
        });
    }
    Ok(heads)
}

/// The objects the holders name, each once: of `refs`, those whose name, and whose symbolic ref's
/// target where it is one, lie outside `excluded_prefix`; of `heads`, each that names a commit and
/// is detached or on a branch outside it. A symbolic ref's target, as [`crate::list_refs`] gives
/// it, and a HEAD's branch are already the end of their chains, measured with git 2.53.0, a chain
/// through `HEAD` included; a target outside `refs/`, such as `ORIG_HEAD`, lies outside the
/// prefix, and holds what it names, as a ref outside it does.
fn holders(refs: &[ListedRef], heads: &[WorktreeHead], excluded_prefix: &str) -> Vec<ObjectId> {
    let outside = |name: &str| !name.starts_with(excluded_prefix);
    let from_refs = refs
        .iter()
        .filter(|r| outside(&r.name) && r.symref.as_deref().is_none_or(outside))
        .map(|r| &r.id);
    let from_heads = heads.iter().filter_map(|h| match h {
        WorktreeHead::At { commit, branch } if branch.as_deref().is_none_or(outside) => {
            Some(commit)
        }
        _ => None,
    });
    let unique: BTreeSet<&ObjectId> = from_refs.chain(from_heads).collect();
    unique.into_iter().cloned().collect()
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

    /// The claim: a message is read from the commit's object, so a configuration of `git log` does
    /// not reach it: under `log.showSignature`, with a `gpg.program` that writes to its stderr,
    /// which `git log` prints before the message, a signed commit's message comes back alone,
    /// with no newline added; and a replace ref is not followed. Mutation checked: `commit_message`'s
    /// body made `git log -1 --format=%B <sha>`, as it read before; caught.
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
        let message = commit_message(repo, signed.as_str()).expect("a message");
        assert_eq!(message, "the subject\n\nthe body\n");
        // A replace ref is not followed: the message is the stored object's.
        git(repo)
            .args(["replace", signed.as_str(), base.as_str()])
            .output()
            .expect("replaced");
        assert_eq!(
            commit_message(repo, signed.as_str()).expect("a message"),
            "the subject\n\nthe body\n"
        );
        assert!(commit_message(repo, "HEAD").is_err(), "no full object name");
    }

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

    /// The claim: the paths two trees differ by are every path added, removed or changed, a moved
    /// file at both of its paths, none for equal trees; and the patch-id of a change is the same
    /// over another base where the change applies at another line, and where another change sits
    /// in the lines around it, differs for another change, and is none for equal trees. Mutations
    /// checked, in `patch_id`: `"-p"` made `"--stat"`, which prints no patch; caught; `"-U0", `
    /// removed, which hashes the lines around the change; caught. `"--no-renames"` removed from `TREE_DIFF` survives with
    /// `diff.renames` set, measured on git 2.53.0: `diff-tree` reads no `diff.renames`, so the
    /// option guards only against a rename detection a later option would turn on.
    #[test]
    fn two_trees_differ_by_their_paths_and_a_change_keeps_its_patch_id_over_another_base() {
        let scratch = isolated_repository("patch-id");
        let repo = scratch.path();
        let lines = |changed: &[(usize, &str)]| {
            let mut text = String::new();
            for n in 1..=20 {
                let line = changed
                    .iter()
                    .find(|(at, _)| *at == n)
                    .map_or_else(|| format!("line {n}"), |(_, l)| (*l).to_string());
                text.push_str(&line);
                text.push('\n');
            }
            text
        };
        let blob = |text: &str| hash_raw(repo, "blob", text.as_bytes());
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
        let base = blob(&lines(&[]));
        let other_base = blob(&lines(&[(1, "one"), (2, "two")]));
        let changed = blob(&lines(&[(15, "fifteen")]));
        let changed_over_other = blob(&lines(&[(1, "one"), (2, "two"), (15, "fifteen")]));
        let changed_otherwise = blob(&lines(&[(15, "FIFTEEN")]));
        let near_base = blob(&lines(&[(13, "thirteen")]));
        let changed_over_near = blob(&lines(&[(13, "thirteen"), (15, "fifteen")]));
        let t0 = tree(&[("a.md", &base)]);
        let t1 = tree(&[("a.md", &changed)]);
        let u0 = tree(&[("a.md", &other_base)]);
        let u1 = tree(&[("a.md", &changed_over_other)]);
        let v1 = tree(&[("a.md", &changed_otherwise)]);
        let w0 = tree(&[("a.md", &near_base)]);
        let w1 = tree(&[("a.md", &changed_over_near)]);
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

        let id = patch_id(repo, &t0, &t1).expect("read").expect("a patch");
        assert_eq!(patch_id(repo, &u0, &u1).expect("read"), Some(id.clone()));
        assert_eq!(patch_id(repo, &w0, &w1).expect("read"), Some(id.clone()));
        assert_ne!(patch_id(repo, &t0, &v1).expect("read"), Some(id));
        assert_eq!(patch_id(repo, &t0, &t0).expect("read"), None);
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

    /// The claim: the branch of a tip over a base is the commits after their merge base up to the
    /// tip, oldest first, the tip of a side branch included, and `None` where the two share no
    /// commit. Mutation checked, in `branch_commits`: `return Ok(None)` made
    /// `return Ok(Some(Vec::new()))`; caught. The listing of `{start}..{tip}` made `{base}..{tip}`
    /// survives, and is equivalent: git lists the same commits for both wherever a merge base
    /// exists, so the merge base serves to tell that none does.
    #[test]
    fn a_branch_is_the_commits_after_the_merge_base_up_to_the_tip() {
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
            Some(vec![one.as_str().to_string(), two.as_str().to_string()])
        );
        git(repo)
            .args(["checkout", "-q", "--orphan", "other"])
            .output()
            .expect("an orphan branch");
        let other = commit_all(repo, "unrelated");
        assert_eq!(branch_commits(repo, &other, &two).expect("none"), None);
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

    /// The claim: the commits only a tip reaches are those no holder reaches; a second ref under
    /// the prefix at the same commits holds nothing; a tag, a remote-tracking ref, the stash and a
    /// detached HEAD each hold, alone, what they reach (B8 of the adversarial review of
    /// `backups`); a symbolic ref outside the prefix whose chain ends under it, the HEAD of the
    /// main worktree and that of a linked one pointing under it, hold nothing (finding 1 of the
    /// adversarial review of the repairs of step 5), while a linked worktree's detached HEAD
    /// holds; a commit a grafts line alone makes
    /// reachable is held by none (B3), and a commit replaced by another is read with its stored
    /// parents. Mutations checked: in `commits_only_reached_by`, `.env("GIT_GRAFT_FILE",
    /// "/dev/null")` removed, and `"--no-replace-objects", ` removed; in `holders`,
    /// `outside(&r.name) && r.symref.as_deref().is_none_or(outside)` made `outside(&r.name)`, and
    /// the guard `if branch.as_deref().is_none_or(outside)` removed; in `worktree_heads`,
    /// `for head in parse_worktree_heads(&out)? {` made
    /// `for head in parse_worktree_heads(&out)?.into_iter().take(1) {`, which drops every linked
    /// worktree's HEAD; each caught.
    #[test]
    fn the_commits_only_a_tip_reaches_are_those_no_holder_reaches() {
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

        // A symbolic ref outside the prefix whose chain ends under it holds nothing, a chain of
        // two included.
        let backup = format!("{prefix}reword/main/a");
        let only = [third.clone(), second.clone()];
        git(repo)
            .args(["symbolic-ref", "refs/heads/keep", &backup])
            .output()
            .expect("a symbolic ref to the backup");
        git(repo)
            .args(["symbolic-ref", "refs/heads/alias", "refs/heads/keep"])
            .output()
            .expect("a chain of two");
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            only,
            "a symbolic ref into the prefix"
        );
        // The HEAD of the main worktree pointing into the prefix holds nothing.
        git(repo)
            .args(["symbolic-ref", "HEAD", &backup])
            .output()
            .expect("HEAD on the backup");
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            only,
            "HEAD into the prefix"
        );
        git(repo)
            .args(["symbolic-ref", "HEAD", "refs/heads/main"])
            .output()
            .expect("HEAD back on main");
        for name in ["refs/heads/alias", "refs/heads/keep"] {
            git(repo)
                .args(["symbolic-ref", "-d", name])
                .output()
                .expect("the symbolic ref removed");
        }
        // A linked worktree: its HEAD pointing into the prefix holds nothing; detached at
        // `third`, it holds.
        let linked_dir = tempfile::TempDir::with_prefix("klarch-git-linked-").expect("a directory");
        let linked = linked_dir.path().join("w");
        git(repo)
            .args(["worktree", "add", "-q", "--detach"])
            .args([linked.as_os_str(), std::ffi::OsStr::new(first.as_str())])
            .output()
            .expect("a linked worktree");
        git(&linked)
            .args(["symbolic-ref", "HEAD", &backup])
            .output()
            .expect("the linked HEAD on the backup");
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            only,
            "a linked HEAD into the prefix"
        );
        git(&linked)
            .args(["update-ref", "--no-deref", "HEAD", third.as_str()])
            .output()
            .expect("the linked HEAD detached at third");
        assert_eq!(
            commits_only_reached_by(repo, &third, prefix).expect("the commits"),
            [],
            "a detached linked HEAD"
        );
        git(&linked)
            .args(["update-ref", "--no-deref", "HEAD", first.as_str()])
            .output()
            .expect("the linked HEAD detached at first");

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

    /// The claim: the parser of `git log --raw -z` reads each record's path by its position after
    /// the header, so a path that opens with `:`, one that opens with a newline and one that holds
    /// a newline are read whole; it keeps an addition, a modification and a type change to a blob,
    /// and drops a deletion, a directory and a gitlink. Mutations checked, in
    /// `log_raw_additions`: `let path = fields.next().ok_or_else(|| {` made
    /// `let path = fields.clone().next().ok_or_else(|| {`, which reads the path again as a field;
    /// `path.to_vec(),` made `trim_newlines(path).to_vec(),`; `matches!(status, "A" | "M" | "T")`
    /// made `matches!(status, "A" | "M")`; each caught.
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

    /// The claim: the additions are grouped by blob in the order first met, each blob's paths in
    /// that order, each path's commits once, and a blob the base holds is left out. Mutations
    /// checked, in `grouped`: `held.contains(&id)` made `false`; `.position(|b| b.id == id)` made
    /// `.position(|_| false)`; `.find(|p| p.path == path)` made `.find(|_| false)`; and
    /// `if !p.commits.contains(&commit) {` made `if true {`; each caught.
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

    /// The claim: the listing of the worktrees reads a HEAD on a branch with its commit and the
    /// end of its chain, a detached HEAD with its commit and no branch, an unborn branch's all-zero
    /// id as no commit, and a bare main worktree as one whose HEAD is read apart; it leaves out a
    /// record git marks `prunable` and keeps one marked `locked` alone; and the holders
    /// are each ref outside the prefix whose target, where it is symbolic, lies outside it too,
    /// and each HEAD naming a commit that is detached or on a branch outside it, each object once.
    /// Mutations checked: in `parse_worktree_heads`, `Some(id) if id.as_str().bytes().all(|b| b ==
    /// b'0') => WorktreeHead::Unborn,` removed, which reads the unborn branch as at the all-zero
    /// commit; `_ if bare => WorktreeHead::Bare,` removed, which refuses the bare record; in
    /// `holders`, `let unique: BTreeSet<&ObjectId> =` made `let unique: Vec<&ObjectId> =`, which
    /// names one object twice; in `parse_worktree_heads`, `if prunable {` made `if false {`, which
    /// reads the prunable record's HEAD; each caught.
    #[test]
    fn the_worktrees_heads_and_the_holders_are_read_from_the_listings() {
        let id = |n: u8| ObjectId::from_hex(&format!("{n:02x}").repeat(20)).expect("an id");
        let listing = format!(
            "worktree /b\0bare\0\0\
             worktree /m\0HEAD {}\0branch refs/heads/main\0\0\
             worktree /d\0HEAD {}\0detached\0\0\
             worktree /u\0HEAD {}\0branch refs/heads/new\0\0\
             worktree /p\0HEAD {}\0detached\0prunable gitdir file points to non-existent location\0\0\
             worktree /l\0HEAD {}\0detached\0locked\0\0",
            id(1),
            id(2),
            "0".repeat(40),
            id(6),
            id(7)
        );
        let heads = parse_worktree_heads(listing.as_bytes()).expect("the heads");
        assert_eq!(
            heads,
            [
                WorktreeHead::Bare,
                WorktreeHead::At {
                    commit: id(1),
                    branch: Some("refs/heads/main".to_string())
                },
                WorktreeHead::At {
                    commit: id(2),
                    branch: None
                },
                WorktreeHead::Unborn,
                WorktreeHead::At {
                    commit: id(7),
                    branch: None
                },
            ]
        );
        assert!(parse_worktree_heads(b"worktree /x\0detached\0\0").is_err());

        let listed = |name: &str, n: u8, symref: Option<&str>| ListedRef {
            name: name.to_string(),
            id: id(n),
            object_type: "commit".to_string(),
            symref: symref.map(str::to_string),
        };
        let prefix = "refs/klarch-history/";
        let refs = [
            listed("refs/heads/main", 1, None),
            listed("refs/heads/keep", 3, Some("refs/klarch-history/a")),
            listed("refs/heads/to-main", 1, Some("refs/heads/main")),
            listed("refs/klarch-history/a", 3, None),
            listed("refs/tags/t", 4, None),
        ];
        let heads = [
            WorktreeHead::At {
                commit: id(3),
                branch: Some("refs/klarch-history/a".to_string()),
            },
            WorktreeHead::At {
                commit: id(5),
                branch: None,
            },
            WorktreeHead::At {
                commit: id(1),
                branch: Some("refs/heads/main".to_string()),
            },
            WorktreeHead::Unborn,
            WorktreeHead::Bare,
        ];
        assert_eq!(holders(&refs, &heads, prefix), [id(1), id(4), id(5)]);
    }

    /// The claim: the HEAD of a bare repository, which the listing of the worktrees names no HEAD
    /// for, holds what it reaches where it is detached, read from a linked worktree, and nothing
    /// where it points into the prefix. Mutation checked, in `worktree_heads`, the arm that reads
    /// the bare HEAD, `heads.push(if code == 0 {` made `heads.push(if false {`, which reads it as
    /// unborn; caught.
    #[test]
    fn a_bare_repository_s_head_holds_what_it_reaches() {
        let scratch = isolated_repository("only-reached-bare");
        let repo = scratch.path();
        write(repo, "a.md", "a\n");
        let first = commit_all(repo, "first");
        write(repo, "a.md", "b\n");
        let second = commit_all(repo, "second");
        let bare = repo.join("bare.git");
        git(repo)
            .args(["clone", "-q", "--bare", "."])
            .args([&bare])
            .output()
            .expect("a bare clone");
        let linked = repo.join("linked");
        git(&bare)
            .args(["worktree", "add", "-q", "--detach"])
            .args([linked.as_os_str(), std::ffi::OsStr::new(first.as_str())])
            .output()
            .expect("a linked worktree of the bare clone");
        let prefix = "refs/klarch-test/";
        git(&bare)
            .args(["update-ref", "refs/heads/main", first.as_str()])
            .output()
            .expect("main moved back");
        crate::create_ref(&bare, &format!("{prefix}a"), &second).expect("a ref");
        git(&bare)
            .args(["update-ref", "--no-deref", "HEAD", second.as_str()])
            .output()
            .expect("the bare HEAD detached at second");
        assert_eq!(
            commits_only_reached_by(&linked, &second, prefix).expect("the commits"),
            []
        );
        git(&bare)
            .args(["symbolic-ref", "HEAD", &format!("{prefix}a")])
            .output()
            .expect("the bare HEAD into the prefix");
        assert_eq!(
            commits_only_reached_by(&linked, &second, prefix).expect("the commits"),
            [second]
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
