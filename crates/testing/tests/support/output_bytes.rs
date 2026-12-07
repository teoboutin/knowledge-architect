//! The byte instrument of `spec@plans@structured-findings`: every run of one of the checker's
//! commands that a test makes through [`super::run_in`] or [`super::run_with_env`] is recorded
//! whole, its stdout, its stderr, its exit code, the bytes of each file it writes or removes and
//! each entry of git's index it changes, and compared with the record kept under
//! `tests/output-bytes/<test file>/<test>.txt`.
//!
//! It exists while the spec moves the checker's printing into a renderer: the spec's claim is that
//! no byte changes, and a claim of absence is checked whole, per
//! `design@knowledge-architect@cause-text-by-fragment-unless-absence`. The spec removes it once the
//! printed text is declared internal, since a test may then pin no printed text.
//!
//! `KLARCH_OUTPUT_BYTES=record` rewrites the records from the runs; any other run compares. What
//! differs between two runs of the same test on one machine is replaced before the record is
//! written or compared: the sandbox's temporary directory, this checkout's path, and each commit's
//! object name, which a commit's date changes.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The commands whose output the spec moves into a renderer: the checker's, and those of `create`,
/// which end with a check.
const RECORDED: &[&str] = &[
    "check",
    "index",
    "commits",
    "install-agent-skills",
    "model",
    "init",
    "new-component",
];

thread_local! {
    /// What the current test's recorded runs printed so far, in order.
    static TRANSCRIPT: RefCell<String> = const { RefCell::new(String::new()) };
    static RUNS: RefCell<usize> = const { RefCell::new(0) };
}

/// The state of a directory before a run: each file's bytes, by path under `dir`, and git's index.
pub struct Before {
    dir: PathBuf,
    files: BTreeMap<String, (u64, u64)>,
    index: Vec<String>,
}

/// The snapshot before a run of `args` in `dir`, or `None` for a command the instrument does not
/// record.
pub fn before(dir: &Path, args: &[&str]) -> Option<Before> {
    // The records are taken on Linux, where the blocking CI job runs: another system prints its own
    // path separators and line endings, which no record of this machine holds.
    if !cfg!(target_os = "linux") {
        return None;
    }
    let first = args.first()?;
    if !RECORDED.contains(first) {
        return None;
    }
    // The tests of `check_outcome.rs` assert on the library's outcomes: a run of the binary there
    // prepares a tree, and its bytes are no claim.
    if test_file() == "check_outcome" {
        return None;
    }
    // A run over this checkout, outside its mock projects, prints what the session's own edits
    // change: it is no record of the checker's bytes.
    let mocks = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projects");
    if dir.starts_with(checkout()) && !dir.starts_with(&mocks) {
        return None;
    }
    Some(Before {
        dir: dir.to_path_buf(),
        files: files(dir),
        index: index(dir),
    })
}

/// Record or compare the run of `args` that `before` preceded.
pub fn after(before: Before, args: &[&str], stdout: &str, stderr: &str, code: i32) {
    let dir = &before.dir;
    let mut entry = String::new();
    let n = RUNS.with(|r| {
        *r.borrow_mut() += 1;
        *r.borrow()
    });
    entry.push_str(&format!("=== run {n}: {}\n", args.join(" ")));
    entry.push_str(&format!(
        "--- exit {code}\n--- stdout\n{stdout}\n--- stderr\n{stderr}\n"
    ));
    entry.push_str("--- files\n");
    let now = files(dir);
    for (path, sum) in &now {
        match before.files.get(path) {
            None => entry.push_str(&format!("+ {path} {} {:016x}\n", sum.0, sum.1)),
            Some(old) if old != sum => {
                entry.push_str(&format!("~ {path} {} {:016x}\n", sum.0, sum.1))
            }
            Some(_) => {}
        }
    }
    for path in before.files.keys() {
        if !now.contains_key(path) {
            entry.push_str(&format!("- {path}\n"));
        }
    }
    entry.push_str("--- index\n");
    let index_now = index(dir);
    for line in &before.index {
        if !index_now.contains(line) {
            entry.push_str(&format!("- {line}\n"));
        }
    }
    for line in &index_now {
        if !before.index.contains(line) {
            entry.push_str(&format!("+ {line}\n"));
        }
    }
    let entry = normalized(dir, &entry);
    let whole = TRANSCRIPT.with(|t| {
        t.borrow_mut().push_str(&entry);
        t.borrow().clone()
    });
    let path = record_path();
    if std::env::var("KLARCH_OUTPUT_BYTES").as_deref() == Ok("record") {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the record directory");
        std::fs::write(&path, &whole).expect("the record is written");
        return;
    }
    let recorded = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "no record at {}: run with KLARCH_OUTPUT_BYTES=record\n{entry}",
            path.display()
        )
    });
    if !recorded.starts_with(&whole) {
        let start = whole.len() - entry.len();
        let kept = recorded.get(start..).unwrap_or("");
        let end = kept[1..].find("\n=== run ").map_or(kept.len(), |i| i + 2);
        panic!(
            "run {n} differs from the record {}\n--- recorded\n{}\n--- now\n{entry}",
            path.display(),
            &kept[..end.min(kept.len())]
        );
    }
}

/// `tests/output-bytes/<test file>/<test>.txt`: the test file from this executable's name, the test
/// from its thread's.
/// The test file whose executable runs, as cargo names it without its hash.
fn test_file() -> String {
    let exe = std::env::current_exe().expect("this test's path");
    let stem = exe
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("a test executable's name");
    stem.rsplit_once('-').map_or(stem, |(f, _)| f).to_string()
}

fn record_path() -> PathBuf {
    let file = test_file();
    let thread = std::thread::current();
    let test = thread.name().unwrap_or("main").replace("::", "-");
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/output-bytes")
        .join(file)
        .join(format!("{test}.txt"))
}

/// Each file under `dir`, `.git` and `target` left out, with its length and a hash of its bytes.
fn files(dir: &Path) -> BTreeMap<String, (u64, u64)> {
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, (u64, u64)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == ".git" || name == "target" {
            continue;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let rel = path
            .strip_prefix(root)
            .expect("under the root")
            .to_string_lossy()
            .replace('\\', "/");
        if kind.is_dir() {
            walk(root, &path, out);
        } else if kind.is_symlink() {
            let target = std::fs::read_link(&path).unwrap_or_default();
            out.insert(rel, (0, hash(target.to_string_lossy().as_bytes())));
        } else if let Ok(bytes) = std::fs::read(&path) {
            out.insert(rel, (bytes.len() as u64, hash(&bytes)));
        }
    }
}

fn hash(bytes: &[u8]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// The checkout this test is built from.
fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root")
}

/// The top of the repository that holds `dir`, where it is one of the test's own: never this
/// checkout, whose index and commits the session changes as it works.
fn repository(dir: &Path) -> Option<&Path> {
    dir.ancestors()
        .find(|a| a.join(".git").exists())
        .filter(|top| !checkout().starts_with(top))
}

/// `git ls-files -s` of the repository that holds `dir`, where it is one of the test's own.
fn index(dir: &Path) -> Vec<String> {
    let Some(top) = repository(dir) else {
        return Vec::new();
    };
    git(top, &["ls-files", "-s"])
        .lines()
        .map(str::to_string)
        .collect()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(dir)
        .output();
    match out {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        _ => String::new(),
    }
}

/// `text` with what differs between two runs replaced: the temporary directory the sandbox sits
/// in, this checkout's path, and each commit's object name, full or abbreviated.
fn normalized(dir: &Path, text: &str) -> String {
    let mut text = text.to_string();
    let mut roots: Vec<(String, &str)> = Vec::new();
    if let Some(scratch) = dir.ancestors().find(|a| {
        a.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("klarch-"))
    }) {
        if let Ok(real) = scratch.canonicalize() {
            roots.push((real.to_string_lossy().into_owned(), "<scratch>"));
        }
        roots.push((scratch.to_string_lossy().into_owned(), "<scratch>"));
    }
    roots.push((checkout().to_string_lossy().into_owned(), "<checkout>"));
    roots.sort_by_key(|(r, _)| std::cmp::Reverse(r.len()));
    for (root, name) in roots {
        if !root.is_empty() {
            text = text.replace(&root, name);
        }
    }
    if let Some(top) = repository(dir) {
        let commits: Vec<String> = git(top, &["rev-list", "--all", "--reverse"])
            .lines()
            .map(str::to_string)
            .collect();
        text = commit_names_replaced(&text, &commits);
    }
    text
}

/// Each run of hexadecimal digits, seven long or more, that begins one of `commits`, replaced by
/// `<commit n>`, `n` its place in `commits`.
fn commit_names_replaced(text: &str, commits: &[String]) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        let boundary = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if boundary && hex(bytes[i]) {
            let mut j = i;
            while j < bytes.len() && hex(bytes[j]) {
                j += 1;
            }
            let after = j == bytes.len() || !bytes[j].is_ascii_alphanumeric();
            let token = &text[i..j];
            if after && token.len() >= 7 {
                if let Some(n) = commits.iter().position(|c| c.starts_with(token)) {
                    out.push_str(&format!("<commit {}>", n + 1));
                    i = j;
                    continue;
                }
            }
            out.push_str(token);
            i = j;
            continue;
        }
        let ch = text[i..].chars().next().expect("a char");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}
