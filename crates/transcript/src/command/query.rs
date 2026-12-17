//! Acquire the project evidence and select by handle, scope and raw bounds.
//! Rendering and redaction happen after selection.
use super::*;

/// The roots whose sessions are the project's: its own, and, from a linked worktree, the same path
/// in the main checkout, where the sessions of the work under review ran, per
/// `design@transcript@transcript-directory-resolution`; `None` for every project.
fn root_filter(root: &Path, all_projects: bool) -> Option<Vec<std::path::PathBuf>> {
    if all_projects {
        return None;
    }
    let mut roots = vec![root.to_path_buf()];
    roots.extend(knowledge_architect_git::main_worktree_path(root));
    Some(roots)
}

/// The corpus of the project's files, or of every project's, with each file left out for want of a
/// `cwd` counted in its header.
pub(super) fn read_project(
    root: &Path,
    dir: &Path,
    all_projects: bool,
    subagents: bool,
) -> Result<Corpus, String> {
    read_index(root, dir, all_projects, subagents).map(|(corpus, _)| corpus)
}

type Omitted = Vec<(PathBuf, usize)>;

pub(super) fn read_index(
    root: &Path,
    dir: &Path,
    all_projects: bool,
    subagents: bool,
) -> Result<(Corpus, Omitted), String> {
    let found = project_files(dir, root_filter(root, all_projects).as_deref())?;
    let mut corpus = Corpus::read(dir, &found.files, subagents)?;
    note_no_cwd(&mut corpus, &found.no_cwd);
    Ok((corpus, found.no_cwd))
}

pub(super) fn note_no_cwd(corpus: &mut Corpus, no_cwd: &[(std::path::PathBuf, usize)]) {
    for (path, line) in no_cwd {
        let name = corpus.name(path);
        corpus.inventory.note_no_cwd(&name, *line);
    }
}

/// Whether a session passes `--branch` and `--since`: one of its lines carries the branch, or has
/// a `cwd` inside the branch's feature worktree. A timestamp is ISO 8601 in UTC, so its first ten
/// characters compare as text with a `YYYY-MM-DD` date.
pub(super) fn session_kept(
    session: &Session,
    branch: &Option<String>,
    worktrees: &[PathBuf],
    since: &Option<String>,
) -> bool {
    branch.as_ref().is_none_or(|b| {
        session.branches.iter().any(|x| x == b)
            || worktrees
                .iter()
                .any(|w| session.cwds.iter().any(|c| cwd_inside(c, w)))
    }) && since
        .as_ref()
        .is_none_or(|d| session.last_timestamp.get(..10).unwrap_or("") >= d.as_str())
}

/// Whether a `cwd` lies in `worktree` or below it, component by component, compared as written and,
/// failing that, resolved: the harness writes the shell's spelling, git the resolved one, as `/var`
/// and `/private/var` differ on macOS, or a checkout reached through a symbolic link. The file
/// system is read here, and only where the spellings differ: a pure comparison would need every
/// `cwd` of every session resolved before the filter, by the same reads, most of them for a `cwd`
/// the comparison as written settles.
pub(super) fn cwd_inside(cwd: &str, worktree: &Path) -> bool {
    let cwd = Path::new(cwd);
    if cwd.starts_with(worktree) {
        return true;
    }
    match (resolved(cwd), resolved(worktree)) {
        (Some(c), Some(w)) => c.starts_with(w),
        _ => false,
    }
}

/// `path` with its longest existing ancestor canonicalized and the rest kept as written, since a
/// feature worktree removed once its branch landed exists no more while its clone does; `None` where
/// no ancestor exists, or a missing component is `..`.
fn resolved(path: &Path) -> Option<PathBuf> {
    let mut missing = Vec::new();
    let mut at = path;
    loop {
        if let Ok(mut found) = at.canonicalize() {
            found.extend(missing.iter().rev());
            return Some(found);
        }
        missing.push(at.file_name()?);
        at = at.parent()?;
    }
}

/// The index of the entry `show` starts at: the first line the owner typed holding the text, or the
/// first kept line at the line number or after it; `None` where none is.
pub(super) fn start(entries: &[&Entry], from: &ShowFrom) -> Option<usize> {
    match from {
        ShowFrom::Text(text) => entries
            .iter()
            .position(|e| e.label.owner_typed() && contains_words(&e.text, text)),
        ShowFrom::Line(line) => entries.iter().position(|e| e.line >= *line),
    }
}

/// The count of entries `show` prints, from the first, where it ends: up to the first line the
/// owner typed holding the text after the first entry, or up to the last kept line at the line
/// number or before it; `None` where none is.
pub(super) fn end(entries: &[&Entry], to: &ShowTo) -> Option<usize> {
    match to {
        ShowTo::Text(text) => entries
            .iter()
            .skip(1)
            .position(|e| e.label.owner_typed() && contains_words(&e.text, text))
            .map(|i| i + 2),
        ShowTo::Line(line) => match entries.iter().take_while(|e| e.line <= *line).count() {
            0 => None,
            n => Some(n),
        },
    }
}

/// The session `arg` names: a handle exactly, or a prefix of a `sessionId` that names one session.
pub(super) fn resolve(sessions: &[Session], arg: &str) -> Result<usize, String> {
    if let Some(i) = sessions.iter().position(|s| s.handle == arg) {
        return Ok(i);
    }
    let candidates: Vec<usize> = (0..sessions.len())
        .filter(|&i| sessions[i].session_id.starts_with(arg))
        .collect();
    match candidates.as_slice() {
        [one] => Ok(*one),
        [] => Err(format!("no session is named \"{arg}\"")),
        many => Err(format!(
            "\"{arg}\" names {} sessions: {}",
            many.len(),
            many.iter()
                .map(|&i| sessions[i].handle.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Whether `text` contains `words`, every whitespace character but `\n` and `\r` read as a space on
/// both sides: a message can hold a non-breaking space where the words searched for hold a typed one.
pub(super) fn contains_words(text: &str, words: &str) -> bool {
    let spaced = |s: &str| -> String {
        s.chars()
            .map(|c| {
                if c.is_whitespace() && c != '\n' && c != '\r' {
                    ' '
                } else {
                    c
                }
            })
            .collect()
    };
    spaced(text).contains(&spaced(words))
}
