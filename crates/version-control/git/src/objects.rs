//! Reads and writes git's objects as they are stored: commits with every header, and trees one
//! level at a time without an index. Why is in `design@git@commits-rewritten-from-the-raw-object`.

use crate::invocation::{git, Invocation};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::path::Path;

/// The full name of a git object, in lowercase: 40 hexadecimal digits in a SHA-1 repository, 64 in
/// a SHA-256 one. It can stand among git's arguments, since it is never read as an option or a ref.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(String);

impl ObjectId {
    /// `text` as a full object name, or `None` for anything else, such as an abbreviation,
    /// uppercase digits or `HEAD`. Resolve a revision with [`crate::commit_of`] first.
    pub fn from_hex(text: &str) -> Option<ObjectId> {
        let hex = text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (hex && matches!(text.len(), 40 | 64)).then(|| ObjectId(text.to_string()))
    }

    /// The hexadecimal digits.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The length of the name in bytes inside a tree object.
    fn raw_len(&self) -> usize {
        self.0.len() / 2
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Reads an object name that git printed. `what` names the command for the error.
pub(crate) fn printed_id(bytes: &[u8], what: &str) -> io::Result<ObjectId> {
    let text = String::from_utf8_lossy(bytes);
    ObjectId::from_hex(text.trim()).ok_or_else(|| {
        io::Error::other(format!(
            "{what} printed `{}`, which is no object name",
            text.trim()
        ))
    })
}

/// What an entry of a tree names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    /// A file, or the target of a symbolic link.
    Blob,
    /// A directory, mode `40000`.
    Tree,
    /// A submodule's commit, mode `160000`.
    Commit,
}

impl ObjectKind {
    /// The kind for `mode`, with or without zeros in front. Any mode but the two above is a blob,
    /// one that git does not know included.
    pub fn of_mode(mode: &str) -> ObjectKind {
        match mode.trim_start_matches('0') {
            "40000" => ObjectKind::Tree,
            "160000" => ObjectKind::Commit,
            _ => ObjectKind::Blob,
        }
    }

    fn name(self) -> &'static str {
        match self {
            ObjectKind::Blob => "blob",
            ObjectKind::Tree => "tree",
            ObjectKind::Commit => "commit",
        }
    }
}

/// One entry of a tree object, at that tree's own level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    /// The octal digits as stored: `100644`, `100755`, `120000` for a symbolic link, `40000` for a
    /// tree, `160000` for a gitlink.
    pub mode: String,
    /// What the mode names. Git refuses to write a kind that contradicts the mode.
    pub kind: ObjectKind,
    /// The object the entry names.
    pub id: ObjectId,
    /// The name, without any `/`, as git's bytes, per `design@git@a-path-is-bytes`.
    pub name: Vec<u8>,
}

/// A commit object, byte for byte as git stores it, even headers that this library does not know.
/// Write it with [`write_commit_object`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitObject {
    raw: Vec<u8>,
    /// Read once by `parse`, so the accessor cannot fail.
    tree: ObjectId,
}

/// A signature covers the bytes of the commit, so it is void after a change.
const SIGNATURE_HEADERS: [&[u8]; 2] = [b"gpgsig", b"gpgsig-sha256"];

impl CommitObject {
    /// Read `raw` as a commit object without running git.
    ///
    /// Only the first header is checked. Git refuses a malformed object when
    /// [`write_commit_object`] writes it.
    ///
    /// # Errors
    ///
    /// The first line is not `tree` and a full object name.
    pub fn parse(raw: Vec<u8>) -> io::Result<CommitObject> {
        let first = raw.split(|b| *b == b'\n').next().unwrap_or_default();
        let tree = first
            .strip_prefix(b"tree ")
            .and_then(|hex| ObjectId::from_hex(&String::from_utf8_lossy(hex)))
            .ok_or_else(|| {
                io::Error::other("a commit object whose first header is no `tree` line")
            })?;
        Ok(CommitObject { raw, tree })
    }

    /// The bytes, as git stores them.
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }

    /// The headers with their last newline, the message, and whether there is a blank line between
    /// them. Git stores an object without one. It has no message.
    fn split(&self) -> (&[u8], &[u8], bool) {
        match self.raw.windows(2).position(|w| w == b"\n\n") {
            Some(i) => (&self.raw[..=i], &self.raw[i + 2..], true),
            None => (&self.raw, &[], false),
        }
    }

    /// Each header as its name, its value and its own bytes. The value keeps the lines that
    /// continue it, with the space each begins with, and lacks the last newline. The bytes keep
    /// that newline.
    fn headers(&self) -> Vec<(&[u8], &[u8], &[u8])> {
        let (block, _, _) = self.split();
        let mut out: Vec<(&[u8], &[u8], &[u8])> = Vec::new();
        let mut start = 0;
        while start < block.len() {
            // A line that begins with a space continues the header.
            let mut end = start;
            loop {
                end += block[end..]
                    .iter()
                    .position(|b| *b == b'\n')
                    .map_or(block.len() - end, |i| i + 1);
                if end >= block.len() || block[end] != b' ' {
                    break;
                }
            }
            let bytes = &block[start..end];
            let line = bytes.strip_suffix(b"\n").unwrap_or(bytes);
            let (name, value) = match line.iter().position(|b| *b == b' ') {
                Some(i) => (&line[..i], &line[i + 1..]),
                None => (line, &line[line.len()..]),
            };
            out.push((name, value, bytes));
            start = end;
        }
        out
    }

    /// The commit's tree.
    pub fn tree(&self) -> ObjectId {
        self.tree.clone()
    }

    /// The parents that the object itself names, in order, whatever a replace ref or a grafts file
    /// says.
    pub fn parents(&self) -> Vec<ObjectId> {
        self.ids(b"parent")
    }

    fn ids(&self, name: &[u8]) -> Vec<ObjectId> {
        self.headers()
            .into_iter()
            .filter(|(n, _, _)| *n == name)
            .filter_map(|(_, v, _)| ObjectId::from_hex(&String::from_utf8_lossy(v)))
            .collect()
    }

    /// The value of the first header called `name`, such as `encoding`, or `None`. The lines of a
    /// longer value are joined by newlines, without the space each begins with.
    pub fn header(&self, name: &str) -> Option<Vec<u8>> {
        let (_, value, _) = self
            .headers()
            .into_iter()
            .find(|(n, _, _)| *n == name.as_bytes())?;
        let mut out = Vec::new();
        for (i, line) in value.split(|b| *b == b'\n').enumerate() {
            if i > 0 {
                out.push(b'\n');
                out.extend_from_slice(line.strip_prefix(b" ").unwrap_or(line));
            } else {
                out.extend_from_slice(line);
            }
        }
        Some(out)
    }

    /// The message: every byte after the blank line that ends the headers.
    pub fn message(&self) -> &[u8] {
        self.split().1
    }

    /// Whether the commit has a signature, `gpgsig` or `gpgsig-sha256`.
    pub fn is_signed(&self) -> bool {
        self.headers()
            .iter()
            .any(|(n, _, _)| SIGNATURE_HEADERS.contains(n))
    }

    /// This commit with another tree, other parents and another message, not yet written.
    ///
    /// If all three are the same as before, the result is this commit unchanged, so it keeps its id
    /// and its signature. Otherwise the signature is dropped, and the caller can tell its user so
    /// by asking [`CommitObject::is_signed`] of `self`. Every other header keeps its bytes and its
    /// place.
    ///
    /// The message is not checked. Call [`crate::check_message`] before you write it.
    pub fn rewritten(&self, tree: &ObjectId, parents: &[ObjectId], message: &[u8]) -> CommitObject {
        if *tree == self.tree() && parents == self.parents() && message == self.message() {
            return self.clone();
        }
        let mut raw = Vec::new();
        raw.extend_from_slice(format!("tree {tree}\n").as_bytes());
        for parent in parents {
            raw.extend_from_slice(format!("parent {parent}\n").as_bytes());
        }
        for (name, _, bytes) in self.headers() {
            if name == b"tree" || name == b"parent" || SIGNATURE_HEADERS.contains(&name) {
                continue;
            }
            // Not rebuilt from name and value. That would add a space to a header that has no
            // value.
            raw.extend_from_slice(bytes);
        }
        let (_, _, blank_line) = self.split();
        if blank_line || !message.is_empty() {
            // In an object without a blank line the last header can lack its newline, and
            // `hash-object` refuses that.
            if raw.last() != Some(&b'\n') {
                raw.push(b'\n');
            }
            raw.push(b'\n');
        }
        raw.extend_from_slice(message);
        CommitObject {
            raw,
            tree: tree.clone(),
        }
    }
}

/// The commit object `id` names, as stored. A replace ref or a grafts file changes nothing in it,
/// and no `log.*` setting either, per `grounding@version-control@replaced-objects`.
///
/// # Errors
///
/// `id` names no commit, or git fails, with its reason, as [`Invocation::output`] says.
pub fn read_commit_object(root: &Path, id: &ObjectId) -> io::Result<CommitObject> {
    let raw = git(root)
        .args(["--no-replace-objects", "cat-file", "commit", id.as_str()])
        .output()?;
    CommitObject::parse(raw)
}

/// Store `bytes` as a blob and give its id. No ref, index or file changes, so `git gc` can remove
/// the blob in time unless a tree or an index names it.
///
/// # Errors
///
/// Git fails, with its reason.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn write_blob(root: &Path, bytes: &[u8]) -> io::Result<ObjectId> {
    let out = write_blob_invocation(root).stdin(bytes.to_vec()).output()?;
    printed_id(&out, "`git hash-object`")
}

fn write_blob_invocation(root: &Path) -> Invocation {
    git(root).args(["hash-object", "-w", "--stdin"])
}

fn write_commit_invocation(root: &Path) -> Invocation {
    git(root).args(["hash-object", "-w", "-t", "commit", "--stdin"])
}

/// Store `commit` as it is and give its id, which is the old one if nothing changed. No ref moves.
///
/// # Errors
///
/// Git fails or refuses the object, with its reason. It checks the form, and refuses for example a
/// malformed author line or a NUL byte in the message.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn write_commit_object(root: &Path, commit: &CommitObject) -> io::Result<ObjectId> {
    let out = write_commit_invocation(root)
        .stdin(commit.raw.clone())
        .output()?;
    printed_id(&out, "`git hash-object`")
}

/// The entries of one tree in its stored order, without those of its subtrees. Replace refs are not
/// followed. Otherwise [`write_tree`] would drop entries that a replacement hides.
///
/// # Errors
///
/// - `tree` names no tree, or its bytes cannot be read as one.
/// - Git fails, with its reason.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn read_tree_entries(root: &Path, tree: &ObjectId) -> io::Result<Vec<TreeEntry>> {
    let out = git(root)
        .args(["--no-replace-objects", "cat-file", "--batch"])
        .stdin(format!("{tree}\n").into_bytes())
        .output()?;
    let newline = out.iter().position(|b| *b == b'\n').ok_or_else(|| {
        io::Error::other(format!(
            "`git cat-file --batch` answered nothing for {tree}"
        ))
    })?;
    let header = String::from_utf8_lossy(&out[..newline]).into_owned();
    let fields: Vec<&str> = header.split(' ').collect();
    let size = match fields[..] {
        [_, "tree", size] => size.parse::<usize>().ok(),
        _ => None,
    }
    .ok_or_else(|| {
        io::Error::other(format!(
            "{tree} names no tree: `git cat-file --batch` answered `{header}`"
        ))
    })?;
    let body = out
        .get(newline + 1..newline + 1 + size)
        .ok_or_else(|| io::Error::other(format!("`git cat-file --batch` cut tree {tree} short")))?;
    parse_tree(body, tree.raw_len())
        .ok_or_else(|| io::Error::other(format!("tree {tree} holds bytes that are no tree entry")))
}

/// Reads a tree object. Each entry is `<mode> <name>`, a NUL and the object's name in `raw_len`
/// bytes. `None` means that the bytes have another form.
fn parse_tree(mut body: &[u8], raw_len: usize) -> Option<Vec<TreeEntry>> {
    let mut out = Vec::new();
    while !body.is_empty() {
        let space = body.iter().position(|b| *b == b' ')?;
        let nul = space + body[space..].iter().position(|b| *b == 0)?;
        let raw = body.get(nul + 1..nul + 1 + raw_len)?;
        let mode = String::from_utf8(body[..space].to_vec()).ok()?;
        let hex: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        out.push(TreeEntry {
            kind: ObjectKind::of_mode(&mode),
            mode,
            id: ObjectId(hex),
            name: body[space + 1..nul].to_vec(),
        });
        body = &body[nul + 1 + raw_len..];
    }
    Some(out)
}

fn make_tree_invocation(root: &Path) -> Invocation {
    git(root).args(["mktree", "-z"])
}

/// Store one tree with `entries` and give its id. Git sorts them, and none at all makes the empty
/// tree.
///
/// # Errors
///
/// - A name is empty or holds a NUL byte. This is checked before git runs, since `git mktree -z`
///   would write a malformed tree.
/// - Git fails or refuses an entry, with its reason. It refuses an object that does not exist, one
///   of another kind than the mode says, and a name with `/`.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub(crate) fn make_tree<'a, I>(root: &Path, entries: I) -> io::Result<ObjectId>
where
    I: IntoIterator<Item = &'a TreeEntry>,
{
    let mut input = Vec::new();
    for entry in entries {
        if entry.name.is_empty() || entry.name.contains(&0) {
            return Err(io::Error::other(format!(
                "a tree entry named `{}` cannot be written: a name is not empty and holds no NUL byte",
                String::from_utf8_lossy(&entry.name)
            )));
        }
        input.extend_from_slice(
            format!("{} {} {}\t", entry.mode, entry.kind.name(), entry.id).as_bytes(),
        );
        input.extend_from_slice(&entry.name);
        input.push(0);
    }
    let out = make_tree_invocation(root).stdin(input).output()?;
    printed_id(&out, "`git mktree`")
}

/// One change that [`write_tree`] makes. Paths start at the top of the tree, as git's bytes with
/// `/` between segments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
    /// Put an object at `path`. It replaces what is there, even a whole directory, and creates the
    /// directories above.
    Put {
        /// The path.
        path: Vec<u8>,
        /// The mode, as [`TreeEntry::mode`] spells it.
        mode: String,
        /// The object.
        id: ObjectId,
    },
    /// Remove what is at `path`, with everything below, and each directory this leaves empty.
    /// Nothing happens if the tree does not hold the path.
    Remove {
        /// The path.
        path: Vec<u8>,
    },
}

impl TreeChange {
    fn path(&self) -> &[u8] {
        match self {
            TreeChange::Put { path, .. } | TreeChange::Remove { path } => path,
        }
    }

    fn target(&self) -> Option<(&str, &ObjectId)> {
        match self {
            TreeChange::Put { mode, id, .. } => Some((mode, id)),
            TreeChange::Remove { .. } => None,
        }
    }
}

/// Store the tree `base`, or an empty one, with `changes` made, and give its id. No index is used,
/// so `GIT_INDEX_FILE` has no effect.
///
/// # Errors
///
/// - A path is empty, holds a NUL byte, or has an empty, `.` or `..` segment. Two changes are at
///   one path, or one lies below another. Nothing has been written then.
/// - Git fails, with its reason. Trees written before that stay in the object store, where nothing
///   names them.
///
/// # Panics
///
/// When the system cannot create the thread that writes git's input.
pub fn write_tree(
    root: &Path,
    base: Option<&ObjectId>,
    changes: &[TreeChange],
) -> io::Result<ObjectId> {
    let mut pending = Vec::new();
    for change in changes {
        let path = change.path();
        let valid = !path.contains(&0)
            && path
                .split(|b| *b == b'/')
                .all(|s| !s.is_empty() && s != b"." && s != b"..");
        if !valid {
            return Err(io::Error::other(format!(
                "a tree cannot hold the path `{}`: a path is segments separated by `/`, none \
                 empty, `.` or `..`, with no NUL byte",
                String::from_utf8_lossy(path)
            )));
        }
        pending.push((path, change.target()));
    }
    // All changes are checked before the first write. Look up every directory above a path, not
    // only its neighbour in the sorted order: `a.txt` sorts between `a` and `a/b`.
    let mut paths: BTreeSet<&[u8]> = BTreeSet::new();
    for (path, _) in &pending {
        if !paths.insert(*path) {
            return Err(clash(path));
        }
    }
    for path in &paths {
        for (i, _) in path.iter().enumerate().filter(|(_, b)| **b == b'/') {
            if paths.contains(&path[..i]) {
                return Err(clash(&path[..i]));
            }
        }
    }
    match write_level(root, base, pending)? {
        Some(id) => Ok(id),
        None => make_tree(root, &[]),
    }
}

fn clash(path: &[u8]) -> io::Error {
    io::Error::other(format!(
        "two changes reach `{}`: a path takes one change, and none below it",
        String::from_utf8_lossy(path)
    ))
}

/// A path below the level being written, with the mode and object to put there, or `None` to remove
/// it.
type Pending<'a> = (&'a [u8], Option<(&'a str, &'a ObjectId)>);

/// Writes the subtrees that `changes` reach, then this level. `None` means that the level is empty,
/// and the parent drops it, since git keeps no empty directories.
fn write_level(
    root: &Path,
    tree: Option<&ObjectId>,
    changes: Vec<Pending<'_>>,
) -> io::Result<Option<ObjectId>> {
    let mut entries: BTreeMap<Vec<u8>, TreeEntry> = match tree {
        Some(tree) => read_tree_entries(root, tree)?
            .into_iter()
            .map(|e| (e.name.clone(), e))
            .collect(),
        None => BTreeMap::new(),
    };
    let mut below: BTreeMap<&[u8], Vec<Pending<'_>>> = BTreeMap::new();
    for (path, target) in changes {
        match path.iter().position(|b| *b == b'/') {
            None => match target {
                Some((mode, id)) => {
                    entries.insert(
                        path.to_vec(),
                        TreeEntry {
                            mode: mode.to_string(),
                            kind: ObjectKind::of_mode(mode),
                            id: id.clone(),
                            name: path.to_vec(),
                        },
                    );
                }
                None => {
                    entries.remove(path);
                }
            },
            Some(slash) => below
                .entry(&path[..slash])
                .or_default()
                .push((&path[slash + 1..], target)),
        }
    }
    for (name, changes) in below {
        let subtree = entries
            .get(name)
            .filter(|e| e.kind == ObjectKind::Tree)
            .map(|e| e.id.clone());
        match write_level(root, subtree.as_ref(), changes)? {
            Some(id) => {
                entries.insert(
                    name.to_vec(),
                    TreeEntry {
                        mode: "40000".to_string(),
                        kind: ObjectKind::Tree,
                        id,
                        name: name.to_vec(),
                    },
                );
            }
            None if subtree.is_some() => {
                entries.remove(name);
            }
            // The changes were removals below a file, a gitlink or nothing at all. They reached no
            // path of the tree, so an entry of that name stays.
            None => {}
        }
    }
    if entries.is_empty() {
        return Ok(None);
    }
    make_tree(root, entries.values()).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invocation::tests::{commit_all, hash_raw, isolated_repository, object_counts};

    fn id(repo: &Path, args: &[&str]) -> ObjectId {
        printed_id(&git(repo).args(args).output().expect(args[0]), args[0]).expect("an id")
    }

    /// Compared with `git write-tree`, which is independent of our code. The second half works on a
    /// base: one removal empties the directory `a/b`, and one addition needs two new directories.
    /// The index is filled without files on disk, so the link needs no support from the system.
    #[test]
    fn a_tree_written_level_by_level_equals_the_tree_git_write_tree_writes() {
        let scratch = isolated_repository("write-tree");
        let repo = scratch.path();
        let text = hash_raw(repo, "blob", b"text\n");
        let script = hash_raw(repo, "blob", b"#!/bin/sh\n");
        let target = hash_raw(repo, "blob", b"a/b/c.txt");
        let files = [
            ("100644", &text, "README"),
            ("100644", &text, "a/b/c.txt"),
            ("100644", &script, "a/d.txt"),
            ("100755", &script, "bin/run"),
            ("120000", &target, "link"),
        ];
        for (mode, blob, path) in files {
            git(repo)
                .args(["update-index", "--add", "--cacheinfo"])
                .args([format!("{mode},{blob},{path}")])
                .output()
                .expect("an index entry");
        }
        let expected = id(repo, &["write-tree"]);
        let puts: Vec<TreeChange> = files
            .iter()
            .map(|(mode, blob, path)| TreeChange::Put {
                path: path.as_bytes().to_vec(),
                mode: mode.to_string(),
                id: (*blob).clone(),
            })
            .collect();
        assert_eq!(write_tree(repo, None, &puts).expect("a tree"), expected);

        let top = read_tree_entries(repo, &expected).expect("its entries");
        let named: Vec<(&str, ObjectKind, &[u8])> = top
            .iter()
            .map(|e| (e.mode.as_str(), e.kind, e.name.as_slice()))
            .collect();
        assert_eq!(
            named,
            [
                ("100644", ObjectKind::Blob, &b"README"[..]),
                ("40000", ObjectKind::Tree, b"a"),
                ("40000", ObjectKind::Tree, b"bin"),
                ("120000", ObjectKind::Blob, b"link"),
            ]
        );

        git(repo)
            .args(["update-index", "--force-remove", "a/b/c.txt"])
            .output()
            .expect("an entry removed");
        git(repo)
            .args(["update-index", "--add", "--cacheinfo"])
            .args([format!("100644,{text},new/deep/x")])
            .output()
            .expect("an entry added");
        let changed = id(repo, &["write-tree"]);
        let changes = [
            TreeChange::Remove {
                path: b"a/b/c.txt".to_vec(),
            },
            TreeChange::Put {
                path: b"new/deep/x".to_vec(),
                mode: "100644".to_string(),
                id: text.clone(),
            },
        ];
        assert_eq!(
            write_tree(repo, Some(&expected), &changes).expect("a tree"),
            changed
        );
        assert_eq!(
            write_tree(repo, None, &[]).expect("the empty tree"),
            id(repo, &["mktree"])
        );
    }

    /// `a.txt` and `a-` sort between `a` and what lies below it, so a check of neighbours alone
    /// would miss the clash. The count of objects shows that the refusal comes before any write.
    #[test]
    fn a_change_a_tree_cannot_hold_is_refused_before_any_write() {
        let scratch = isolated_repository("write-tree-refused");
        let repo = scratch.path();
        let blob = hash_raw(repo, "blob", b"x\n");
        let put = |path: &str| TreeChange::Put {
            path: path.as_bytes().to_vec(),
            mode: "100644".to_string(),
            id: blob.clone(),
        };
        let before = object_counts(repo);
        for changes in [
            vec![put("a//b")],
            vec![put("/a")],
            vec![put("a/./b")],
            vec![put("a/../b")],
            vec![put("")],
            vec![put("ok"), put("a"), put("a/b")],
            vec![put("a"), put("a.txt"), put("a/b")],
            vec![put("a/b/c"), put("a-"), put("a")],
            vec![
                put("a"),
                TreeChange::Remove {
                    path: b"a".to_vec(),
                },
            ],
        ] {
            assert!(write_tree(repo, None, &changes).is_err(), "{changes:?}");
        }
        assert_eq!(object_counts(repo), before);
    }

    /// A rewrite must not lose files of the base. A removal below a file `f` must not drop `f`, and
    /// a replace ref on a directory must not put the replacement's entries into the new tree.
    #[test]
    fn a_change_under_a_file_or_a_replaced_subtree_keeps_what_the_base_holds() {
        let scratch = isolated_repository("write-tree-base");
        let repo = scratch.path();
        let commit = commit_all(repo, "a commit a gitlink names");
        let blob = |text: &str| hash_raw(repo, "blob", text.as_bytes());
        let put = |path: &str, mode: &str, id: &ObjectId| TreeChange::Put {
            path: path.as_bytes().to_vec(),
            mode: mode.to_string(),
            id: id.clone(),
        };
        let (f, orig, new, x) = (blob("f\n"), blob("orig\n"), blob("new\n"), blob("x\n"));
        let file = put("f", "100644", &f);
        let gitlink = put("g", "160000", &commit);
        let original = put("d/orig", "100644", &orig);
        let base = write_tree(
            repo,
            None,
            &[file.clone(), gitlink.clone(), original.clone()],
        )
        .expect("the base");

        let remove = |path: &str| TreeChange::Remove {
            path: path.as_bytes().to_vec(),
        };
        assert_eq!(
            write_tree(repo, Some(&base), &[remove("f/y"), remove("g/y")]).expect("a tree"),
            base,
            "a removal under a file or a gitlink"
        );

        let under = write_tree(
            repo,
            None,
            &[put("f/x", "100644", &x), gitlink.clone(), original.clone()],
        )
        .expect("the expected tree");
        assert_eq!(
            write_tree(repo, Some(&base), &[put("f/x", "100644", &x)]).expect("a tree"),
            under,
            "a put under a file"
        );

        let d = read_tree_entries(repo, &base)
            .expect("the base's entries")
            .into_iter()
            .find(|e| e.name == b"d")
            .expect("d")
            .id;
        let fake = write_tree(repo, None, &[put("fake", "100644", &x)]).expect("a fake tree");
        git(repo)
            .args(["replace", d.as_str(), fake.as_str()])
            .output()
            .expect("a replace ref");
        let expected = write_tree(
            repo,
            None,
            &[file, gitlink, original, put("d/new", "100644", &new)],
        )
        .expect("the expected tree");
        assert_eq!(
            write_tree(repo, Some(&base), &[put("d/new", "100644", &new)]).expect("a tree"),
            expected,
            "a replaced subtree"
        );
    }

    /// The blob holds bytes that are a valid tree entry, so only its type shows that it is no tree.
    #[test]
    fn an_empty_entry_name_and_an_object_that_is_no_tree_are_refused() {
        let scratch = isolated_repository("tree-refused");
        let repo = scratch.path();
        let blob = hash_raw(repo, "blob", b"x\n");
        let before = object_counts(repo);
        for name in [&b""[..], b"a\0b"] {
            let entry = TreeEntry {
                mode: "100644".to_string(),
                kind: ObjectKind::Blob,
                id: blob.clone(),
                name: name.to_vec(),
            };
            assert!(make_tree(repo, [&entry]).is_err(), "{name:?}");
        }
        assert_eq!(object_counts(repo), before);

        let mut like_a_tree = b"100644 x\0".to_vec();
        like_a_tree.extend_from_slice(&[7; 20]);
        let fake = hash_raw(repo, "blob", &like_a_tree);
        assert!(read_tree_entries(repo, &fake).is_err());
    }
    /// The signature spans several lines, and the message holds a `#` line and blank lines at its
    /// end, which git's own clean-up would remove.
    #[test]
    fn a_commit_object_reads_its_headers_whole_and_its_message_byte_for_byte() {
        let tree = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
        let raw = format!(
            "tree {tree}\nauthor a <a@x> 1 +0000\ncommitter c <c@x> 2 +0000\n\
             encoding ISO-8859-1\ngpgsig -----BEGIN-----\n \n line\n -----END-----\n\n\
             subject\n\n# kept\n\n\n"
        );
        let commit = CommitObject::parse(raw.clone().into_bytes()).expect("a commit");
        assert_eq!(commit.tree().as_str(), tree);
        assert!(commit.parents().is_empty());
        assert_eq!(
            commit.header("encoding").as_deref(),
            Some(&b"ISO-8859-1"[..])
        );
        assert_eq!(
            commit.header("gpgsig").as_deref(),
            Some(&b"-----BEGIN-----\n\nline\n-----END-----"[..])
        );
        assert_eq!(commit.message(), b"subject\n\n# kept\n\n\n");
        assert!(commit.is_signed());
        let unsigned = commit.rewritten(&commit.tree(), &[], b"other\n");
        assert_eq!(
            unsigned.raw(),
            format!(
                "tree {tree}\nauthor a <a@x> 1 +0000\ncommitter c <c@x> 2 +0000\n\
                 encoding ISO-8859-1\n\nother\n"
            )
            .as_bytes()
        );
        assert!(CommitObject::parse(b"author a\n\nm".to_vec()).is_err());
    }

    /// `git hash-object` stores a header with no value, and a commit without a blank line after its
    /// headers. A rewrite with a new parent must change the `parent` line alone in both. A blank
    /// line is added only to separate a message.
    #[test]
    fn a_rewritten_commit_keeps_a_header_with_no_value_and_a_missing_blank_line() {
        let tree = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
        let old = ObjectId::from_hex(&"1".repeat(40)).expect("an id");
        let new = ObjectId::from_hex(&"2".repeat(40)).expect("an id");
        let tree_id = ObjectId::from_hex(tree).expect("an id");
        for tail in ["x-flag\n", "x-flag\n\n", "x-flag\n\nmessage\n"] {
            let raw = format!("tree {tree}\nparent {old}\nauthor a <a@x> 1 +0000\n{tail}");
            let commit = CommitObject::parse(raw.clone().into_bytes()).expect("a commit");
            let rewritten =
                commit.rewritten(&tree_id, std::slice::from_ref(&new), commit.message());
            assert_eq!(
                rewritten.raw(),
                raw.replace(&format!("parent {old}"), &format!("parent {new}"))
                    .as_bytes(),
                "{tail:?}"
            );
        }
        let bare =
            CommitObject::parse(format!("tree {tree}\nx-flag\n").into_bytes()).expect("a commit");
        assert_eq!(
            bare.rewritten(&tree_id, &[], b"m\n").raw(),
            format!("tree {tree}\nx-flag\n\nm\n").as_bytes()
        );
    }

    /// An `ObjectId` goes among git's arguments unguarded, so `-q` or `HEAD` must never become one.
    #[test]
    fn an_object_id_is_a_full_lowercase_hexadecimal_name() {
        assert!(ObjectId::from_hex(&"a".repeat(40)).is_some());
        assert!(ObjectId::from_hex(&"0".repeat(64)).is_some());
        for refused in [
            "HEAD",
            "-q",
            &"a".repeat(39),
            &"A".repeat(40),
            &"g".repeat(40),
        ] {
            assert!(ObjectId::from_hex(refused).is_none(), "{refused}");
        }
    }
}
