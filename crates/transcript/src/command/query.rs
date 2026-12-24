//! Acquire the project evidence and select by handle, scope and raw bounds.
//! Rendering and redaction happen after selection.
use super::*;

/// Include live verified checkouts. An old registration alone can point
/// to an unrelated project now occupying the same path.
pub(super) fn project_roots(root: &Path) -> Result<Vec<PathBuf>, String> {
    let repo = knowledge_architect_git::registered_worktrees(root)
        .map_err(|_| "cannot verify project worktrees")?;
    let common =
        knowledge_architect_git::common_dir(root).map_err(|_| "cannot locate Git directory")?;
    let mut roots = vec![root.to_path_buf(), repo.principal];
    for registration in repo.linked {
        if !registration.prunable && registration.verify(&common).is_ok() {
            roots.push(registration.path);
        }
    }
    roots.sort();
    roots.dedup();
    Ok(roots)
}

pub(super) fn read_index(
    dir: &Path,
    roots: Option<&[PathBuf]>,
    children: Children<'_>,
    candidate: impl Fn(&Path) -> bool,
    finish: impl FnMut(&mut Corpus),
) -> Result<Corpus, String> {
    let mut found = project_files(dir, roots)?;
    found.files.retain(|path| candidate(path));
    let mut corpus = Corpus::read_each(dir, &found.files, children, finish);
    corpus.note_left_out(found);
    Ok(corpus)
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

/// Compare resolved components. A lexical prefix alone can cross a
/// symlink. Retain the suffix of a deleted checkout and reject traversal.
pub(super) fn cwd_inside(cwd: &str, worktree: &Path) -> bool {
    let cwd = Path::new(cwd);
    if cwd
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return false;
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
    let (provider, prefix) = arg
        .split_once(':')
        .map_or((None, arg), |(p, k)| (Some(p), k));
    let candidates: Vec<usize> = (0..sessions.len())
        .filter(|&i| {
            let session = &sessions[i];
            let harness = if session.handle.starts_with("codex:") {
                "codex"
            } else {
                "claude"
            };
            provider.is_none_or(|p| p == harness)
                && !prefix.is_empty()
                && session.session_id.starts_with(prefix)
        })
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

/// The agent whose id starts with `name`. An id can be printed shortened, so an exact match wins.
pub(super) fn resolve_agent(agents: &[Child], name: &str) -> Result<usize, String> {
    let named = |i: &usize| !name.is_empty() && agents[*i].full_id.starts_with(name);
    let found: Vec<usize> = (0..agents.len()).filter(named).collect();
    if let Some(i) = found.iter().find(|i| agents[**i].full_id == name) {
        return Ok(*i);
    }
    match found.as_slice() {
        [one] => Ok(*one),
        [] => Err(format!("no agent is named \"{name}\"")),
        many => Err(format!(
            "\"{name}\" names {} agents: {}",
            many.len(),
            many.iter()
                .map(|&i| agents[i].full_id.as_str())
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
