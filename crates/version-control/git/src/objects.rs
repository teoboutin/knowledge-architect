//! Git objects read and written raw: an object's id, a commit object's bytes with every header and
//! the message kept, a tree's own entries, and trees written one level at a time, with no index.
//!
//! Why the operations sit in modules by domain, each asking git through `Invocation`:
//! `design@git@operations-in-modules-by-domain`.
//!
//! **Every invocation here that writes an object carries `-c gc.auto=0`**: a rewriter may write
//! objects and may not reorganise the caller's repository, which an automatic `git gc` started by
//! a write would do. Each is built unrun by a private function of this module, which the tests
//! read.

use crate::invocation::{git, Invocation};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::path::Path;

/// The full name of one git object: 40 lowercase hexadecimal digits in a SHA-1 repository, 64 in
/// a SHA-256 one.
///
/// It is never an abbreviation, a ref or a revision expression, so it reaches git as an object
/// name and never as an option: a function that takes one asks git about that object alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(String);

impl ObjectId {
    /// `text` read as a full object name, or `None` where it is anything else: an abbreviation,
    /// uppercase digits, a ref, a revision such as `HEAD`. A revision a caller names is resolved
    /// first, by [`crate::commit_of`], whose answer this reads.
    pub fn from_hex(text: &str) -> Option<ObjectId> {
        let hex = text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (hex && matches!(text.len(), 40 | 64)).then(|| ObjectId(text.to_string()))
    }

    /// The hexadecimal digits.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The number of bytes the name holds in a tree object's binary entry: 20 or 32.
    fn raw_len(&self) -> usize {
        self.0.len() / 2
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An object name git printed, read as an [`ObjectId`], or an error naming what printed it.
pub(crate) fn printed_id(bytes: &[u8], what: &str) -> io::Result<ObjectId> {
    let text = String::from_utf8_lossy(bytes);
    ObjectId::from_hex(text.trim()).ok_or_else(|| {
        io::Error::other(format!(
            "{what} printed `{}`, which is no object name",
            text.trim()
        ))
    })
}

/// What one entry of a tree names, read off its mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    /// A file or a symbolic link's target: any mode but `40000` and `160000`.
    Blob,
    /// A directory: mode `40000`.
    Tree,
    /// A submodule's commit, a gitlink: mode `160000`.
    Commit,
}

impl ObjectKind {
    /// The kind a tree entry of `mode` names, as git reads the mode.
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

/// One entry of one tree, the level a tree object holds, never the entries of its subtrees.
///
/// `mode` is git's octal digits as the tree object stores them: `100644`, `100755`, `120000` for a
/// symbolic link, `40000` for a tree, `160000` for a gitlink. `name` is the entry's name, git's
/// bytes, never decoded, per `design@git@a-path-is-bytes`; it holds no `/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    /// The mode, as above.
    pub mode: String,
    /// What the mode names; [`make_tree`] writes it, and git refuses a kind its mode contradicts.
    pub kind: ObjectKind,
    /// The object the entry names.
    pub id: ObjectId,
    /// The entry's name in its tree.
    pub name: Vec<u8>,
}

/// One commit object, its bytes as git stores them: every header, the signature headers among
/// them, and the message, kept byte for byte.
///
/// It comes from [`read_commit_object`], from [`CommitObject::rewritten`] or from
/// [`CommitObject::parse`], and [`write_commit_object`] writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitObject {
    raw: Vec<u8>,
    /// The tree its first header names, read once by the parse.
    tree: ObjectId,
}

/// The headers that sign a commit's bytes: a signature over bytes a rewrite changed certifies
/// nothing, so [`CommitObject::rewritten`] drops them.
const SIGNATURE_HEADERS: [&[u8]; 2] = [b"gpgsig", b"gpgsig-sha256"];

impl CommitObject {
    /// The bytes `raw` read as a commit object, as git stores one, with no git run: a caller that
    /// holds an object's bytes from elsewhere, such as a test of a check over objects, builds it
    /// here. Nothing but the first header is checked: [`write_commit_object`] has git refuse an
    /// object it cannot store.
    ///
    /// # Errors
    ///
    /// The first header is no `tree` line naming a full object name.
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

    /// The header block, each header's last newline included, the message after the blank line
    /// that ends it, and whether the object holds that blank line. An object with no blank line is
    /// all headers, with an empty message.
    fn split(&self) -> (&[u8], &[u8], bool) {
        match self.raw.windows(2).position(|w| w == b"\n\n") {
            Some(i) => (&self.raw[..=i], &self.raw[i + 2..], true),
            None => (&self.raw, &[], false),
        }
    }

    /// Each header as its name, its whole text after the name's space, continuation lines
    /// included with their leading space, the last newline left out, and its bytes as the object
    /// holds them, the last newline included where the object holds one.
    fn headers(&self) -> Vec<(&[u8], &[u8], &[u8])> {
        let (block, _, _) = self.split();
        let mut out: Vec<(&[u8], &[u8], &[u8])> = Vec::new();
        let mut start = 0;
        while start < block.len() {
            // A header runs to the newline before the next line that does not open with a space.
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

    /// The tree the commit records.
    pub fn tree(&self) -> ObjectId {
        self.tree.clone()
    }

    /// The parents the object itself names, in order, whatever a replace ref or a grafts file
    /// says of them.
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

    /// The value of the first header named `name`, such as `encoding`, its continuation lines
    /// joined by newlines with their leading space removed; `None` where no header has that name.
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

    /// The message, every byte after the blank line that ends the headers.
    pub fn message(&self) -> &[u8] {
        self.split().1
    }

    /// Whether the object carries a `gpgsig` or a `gpgsig-sha256` header.
    pub fn is_signed(&self) -> bool {
        self.headers()
            .iter()
            .any(|(n, _, _)| SIGNATURE_HEADERS.contains(n))
    }

    /// The same commit with `tree`, `parents` and `message`, unwritten.
    ///
    /// **Where all three equal the commit's own, it is the commit itself**, its bytes and so its
    /// id and its signature kept. Otherwise the `tree` and `parent` lines are replaced and the
    /// message is `message`, byte for byte; the signature headers, `gpgsig` and `gpgsig-sha256`,
    /// are dropped, since a signature over changed bytes certifies nothing, and every other
    /// header, `author`, `committer`, `encoding` and any other, is kept byte for byte, in its
    /// order, a header with no value included. The blank line that ends the headers is kept as
    /// the object holds it: an object with none and an empty `message` gains none.
    /// [`CommitObject::is_signed`] on `self` then tells whether a signature was dropped.
    ///
    /// The message is not checked here: a message holding a NUL byte is refused by
    /// [`crate::check_message`], which a caller runs before writing.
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
            // The header's own bytes, never rebuilt from its name and value: a header with no
            // value has no space after its name, and a rebuilt one would gain it.
            raw.extend_from_slice(bytes);
        }
        let (_, _, blank_line) = self.split();
        if blank_line || !message.is_empty() {
            // Only the last header of an object with no blank line can lack its newline, which
            // `hash-object` refuses as an unterminated header; the blank line needs one before it.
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

/// The commit object `id` names, read raw: every header and the message, byte for byte.
///
/// **Read with `--no-replace-objects`**, so a replace ref, which `git replace --graft` writes,
/// hides none of its parents: [`CommitObject::parents`] answers what the object holds. A
/// `.git/info/grafts` line changes nothing here either, since the object's own bytes are read.
/// No `log.*` configuration reaches it, unlike a read through `git log`.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git cat-file` fails, as for an `id` that names no
/// object or an object that is no commit, as [`Invocation::output`] says; an `Err` where the
/// object's first header is no `tree` line.
pub fn read_commit_object(root: &Path, id: &ObjectId) -> io::Result<CommitObject> {
    let raw = git(root)
        .args(["--no-replace-objects", "cat-file", "commit", id.as_str()])
        .output()?;
    CommitObject::parse(raw)
}

/// Write `bytes` into the object store as a blob, and give its id; no ref, no index and no
/// working-tree file is touched, so a blob no tree names is removed by `git gc`.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git hash-object` fails, as [`Invocation::output`] says.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
pub fn write_blob(root: &Path, bytes: &[u8]) -> io::Result<ObjectId> {
    let out = write_blob_invocation(root).stdin(bytes.to_vec()).output()?;
    printed_id(&out, "`git hash-object`")
}

/// `git hash-object -w --stdin`, unrun, with `gc.auto=0`.
fn write_blob_invocation(root: &Path) -> Invocation {
    git(root).args(["-c", "gc.auto=0", "hash-object", "-w", "--stdin"])
}

/// `git hash-object -w -t commit --stdin`, unrun, with `gc.auto=0`.
fn write_commit_invocation(root: &Path) -> Invocation {
    git(root).args([
        "-c",
        "gc.auto=0",
        "hash-object",
        "-w",
        "-t",
        "commit",
        "--stdin",
    ])
}

/// Write `commit` into the object store as it is, and give its id.
///
/// The bytes are written as they stand: writing a [`CommitObject`] that
/// [`CommitObject::rewritten`] answered unchanged gives back the id it was read from. git checks
/// the object before writing it, as `hash-object` does without `--literally`; from git 2.40 that
/// check refuses a message holding a NUL byte, and below it git writes one, so a caller runs
/// [`crate::check_message`] first. No ref moves.
///
/// # Errors
///
/// An `Err` carrying git's reason where `git hash-object` refuses the object or fails, as
/// [`Invocation::output`] says.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
pub fn write_commit_object(root: &Path, commit: &CommitObject) -> io::Result<ObjectId> {
    let out = write_commit_invocation(root)
        .stdin(commit.raw.clone())
        .output()?;
    printed_id(&out, "`git hash-object`")
}

/// What git's own object check answers of a commit object it is asked to hash and not to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CommitCheck {
    /// git accepts the object: its id, the one [`write_commit_object`] would give it.
    Accepted(ObjectId),
    /// git refuses the object, with git's reason.
    Refused(String),
}

/// What [`write_commit_object`] would answer of `commit`, with nothing written: `git hash-object
/// -t commit --stdin` without `-w` makes the same object check, measured with git 2.53.0, which
/// refuses an author line with no email and a NUL byte in the message, exit 128, and leaves the
/// counts of `git count-objects -v` unchanged. Writing nothing, it needs no `gc.auto=0`.
///
/// A refusal and a failed git both exit 128, so a failure is told apart by the same bytes hashed
/// with `--literally`, which skips the object check alone: where that run succeeds, git refused
/// the object; where it fails too, git failed.
///
/// # Errors
///
/// An `Err` carrying git's reason where git fails, both runs failing.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
pub(crate) fn check_commit_object(root: &Path, commit: &CommitObject) -> io::Result<CommitCheck> {
    let hashed = |literally: bool| {
        git(root)
            .args(["hash-object", "-t", "commit"])
            .args(literally.then_some("--literally"))
            .args(["--stdin"])
            .stdin(commit.raw.clone())
            .output()
    };
    match hashed(false) {
        Ok(out) => Ok(CommitCheck::Accepted(printed_id(
            &out,
            "`git hash-object`",
        )?)),
        Err(refused) => {
            hashed(true)?;
            Ok(CommitCheck::Refused(refused.to_string()))
        }
    }
}

/// The entries of the one tree `tree` names, its own level alone, in the order the tree object
/// stores them, read by one `git cat-file --batch`.
///
/// **Read with `--no-replace-objects`**, as [`read_commit_object`] is: a replace ref on the tree
/// hides none of its entries, so [`write_tree`] over a base keeps what the base holds.
///
/// # Errors
///
/// - git fails, with git's reason, as [`Invocation::output`] says;
/// - `tree` names no object, or an object that is no tree;
/// - the object's bytes are not a tree's: an `Err` naming the tree.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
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

/// A tree object's bytes as its entries: each `<mode> <name>`, a NUL, then the object's name in
/// `raw_len` binary bytes. `None` where the bytes break that shape.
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

/// `git mktree -z`, unrun, with `gc.auto=0`.
fn make_tree_invocation(root: &Path) -> Invocation {
    git(root).args(["-c", "gc.auto=0", "mktree", "-z"])
}

/// Write one tree holding `entries`, its own level, and give its id; git sorts the entries.
///
/// No `entries` writes the empty tree. git checks that each entry's object exists and that its
/// kind matches its mode, and refuses a name holding `/`.
///
/// # Errors
///
/// - a name that is empty or holds a NUL byte, before git runs;
/// - git refuses an entry or fails, with git's reason, as [`Invocation::output`] says.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
pub fn make_tree<'a, I>(root: &Path, entries: I) -> io::Result<ObjectId>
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

/// One change [`write_tree`] makes to a tree, at a path from its top, `/` between segments, git's
/// bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
    /// The entry at `path` names `id`, under `mode` as [`TreeEntry`] spells it, replacing what
    /// the path held, a directory included; the directories above it are created as needed.
    Put {
        /// The path.
        path: Vec<u8>,
        /// The mode.
        mode: String,
        /// The object.
        id: ObjectId,
    },
    /// The entry at `path` is removed, with everything under it; a path the tree does not hold
    /// changes nothing, a path under a file or a gitlink included. A directory left empty is
    /// removed too.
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

/// The tree `base` names, or the empty tree, with `changes` made, written with no index, and its
/// id.
///
/// **Each level a change reaches is written again, deepest first**, each by [`make_tree`], and
/// every other subtree is kept by its id, read by [`read_tree_entries`]; no index is read or
/// written, so `GIT_INDEX_FILE` plays no part, per `design@git@index-file-variable-kept`. A tree
/// written from the empty tree with a [`TreeChange::Put`] for every file of a work tree is the
/// tree `git write-tree` writes for that work tree staged.
///
/// # Errors
///
/// - before anything is written: a path that is empty, holds an empty segment, a `.` or a `..`
///   segment, or a NUL byte; two changes at one path; a change at a path and another under it;
/// - git fails, with git's reason, as [`Invocation::output`] says; the trees written before the
///   failure stay in the object store, reached by nothing.
///
/// # Panics
///
/// When the operating system cannot create the thread that writes git's input, as
/// [`Invocation::output`] says.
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
    // Refused before any write, so a run that cannot finish writes no tree at all. Each path's
    // every directory above it is looked up, never its neighbour in sorted order alone: a byte
    // below `/`, as in `a.txt`, sorts between `a` and `a/b`.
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

/// The refusal of two changes that reach `path`: one at it, and another at it or below it.
fn clash(path: &[u8]) -> io::Error {
    io::Error::other(format!(
        "two changes reach `{}`: a path takes one change, and none below it",
        String::from_utf8_lossy(path)
    ))
}

/// A path below the level being written, and what it is to hold: a mode and an object, or
/// nothing.
type Pending<'a> = (&'a [u8], Option<(&'a str, &'a ObjectId)>);

/// One level of [`write_tree`]: `tree`'s entries, or none, with the changes made at this level
/// and each subtree a change reaches written first; `None` where the level ends up empty, which
/// its parent then drops.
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
            // Removed only where it is a directory the changes emptied: below a file, a gitlink
            // or nothing, an empty level means the removals reached no path the tree holds.
            None if subtree.is_some() => {
                entries.remove(name);
            }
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

    /// The claim (C3): a tree written by `write_tree` from the empty tree equals the tree
    /// `git write-tree` writes for the same content, nested directories, an executable file and a
    /// symbolic link included; and a tree written over a base with a path removed, a directory
    /// left empty by it, and a path added under a new nested directory equals `git write-tree`
    /// after the same changes to the index. The index is built by `update-index --cacheinfo`, so
    /// no link is made on disk. Mutation checked, in `write_level`:
    /// `write_level(root, subtree.as_ref(), changes)?` made `write_level(root, None, changes)?`,
    /// which drops the base's level under a changed directory; caught.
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

    /// The claim: a path a tree cannot hold, and two changes reaching one path, are refused before
    /// any object is written, a path sorting between a directory's name and a path under it, as
    /// `a.txt` between `a` and `a/b`, included. Mutation checked, in `write_tree`:
    /// `if paths.contains(&path[..i]) {` made a test of the path's predecessor in sorted order
    /// alone; caught.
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

    /// The claim: over a base, a removal under a file or a gitlink changes nothing; a put under a
    /// file makes that path a directory holding the put; and a replace ref on a subtree of the base
    /// hides none of its entries from the write. Mutations checked: `None if subtree.is_some() =>`
    /// made `None if true =>` in `write_level`, which drops the file; `.filter(|e| e.kind == ObjectKind::Tree)` removed from
    /// `write_level`, which reads the file as a tree; `"--no-replace-objects",` removed from
    /// `read_tree_entries`, which writes the replacement's entries; each caught.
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

    /// The claim: a tree entry with an empty name, or a name holding a NUL byte, is refused before
    /// git runs, which `git mktree -z` would write as a malformed tree; and an object that is no
    /// tree is refused by `read_tree_entries`, a blob whose bytes read as a tree entry included.
    /// Mutations checked: `if entry.name.is_empty() || entry.name.contains(&0) {` made
    /// `if false {` in `make_tree`; `[_, "tree", size] => size` made `[_, _, size] => size` in
    /// `read_tree_entries`; each caught.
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

    /// The claim (C5, objects): every invocation of this module that writes an object carries
    /// `-c gc.auto=0` before its subcommand. Mutation checked: `"gc.auto=0",` removed from
    /// `make_tree_invocation`; caught.
    #[test]
    fn every_writing_invocation_of_the_objects_turns_automatic_gc_off() {
        let root = Path::new(".");
        let expected: [(&str, Invocation, &[&str]); 3] = [
            (
                "write_blob",
                write_blob_invocation(root),
                &["-c", "gc.auto=0", "hash-object", "-w", "--stdin"],
            ),
            (
                "write_commit_object",
                write_commit_invocation(root),
                &[
                    "-c",
                    "gc.auto=0",
                    "hash-object",
                    "-w",
                    "-t",
                    "commit",
                    "--stdin",
                ],
            ),
            (
                "make_tree",
                make_tree_invocation(root),
                &["-c", "gc.auto=0", "mktree", "-z"],
            ),
        ];
        for (function, invocation, args) in expected {
            assert_eq!(invocation.arguments(), args, "{function}");
        }
    }

    /// The claim: a commit object's headers are read whole, a signature's continuation lines
    /// included, and its message is every byte after the blank line, `#` lines and trailing blank
    /// lines kept. Mutation checked, in `CommitObject::headers`: `block[end] != b' '` made
    /// `true`, which ends a header at its first line; caught.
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

    /// The claim (C2, an object of any shape git accepts): a commit rewritten with a new parent
    /// differs from the old only in its `parent` line, a header with no value and an object with
    /// no blank line after its headers included, both of which `git hash-object` writes; a
    /// message given to an object with no blank line gains one before it. Mutations checked, in
    /// `CommitObject::rewritten`: `raw.extend_from_slice(bytes);` made a header rebuilt from its
    /// name, a space and its value; and `if blank_line || !message.is_empty() {` made `if true {`;
    /// each caught.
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

    /// The claim: `ObjectId::from_hex` takes 40 or 64 lowercase hexadecimal digits and nothing
    /// else, a revision, an option, an abbreviation, uppercase digits and a letter past `f`
    /// refused, so an `ObjectId` reaches git as an object name and never as an option. Mutations
    /// checked, in `from_hex`: `b'0'..=b'9' | b'a'..=b'f'` made `b'0'..=b'9' | b'a'..=b'f' |
    /// b'A'..=b'F'`, and `matches!(text.len(), 40 | 64)` made `text.len() >= 39`; each caught.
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
