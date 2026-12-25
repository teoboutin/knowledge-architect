//! Chooses the directories, the sessions and the lines that a command works on. Redaction comes
//! later, so `--from` and `--to` match the original text.
use super::*;

/// The project's directories, which are `root`, the main checkout and every worktree that Git
/// confirms. Another project can stand at the path of an old one. Outside Git it is `root` alone.
pub(super) fn project_roots(root: &Path) -> Result<Vec<PathBuf>, String> {
    // Git's own reason can hold a path, and `show --redact` cannot redact yet.
    let unverified = |_| {
        "cannot verify project worktrees. This happens in a submodule, with a bare repository and \
         while GIT_INDEX_FILE is set. `--all-projects` needs them only with `--redact`"
    };
    if knowledge_architect_git::top_level(root)
        .map_err(unverified)?
        .is_none()
    {
        return Ok(vec![root.to_path_buf()]);
    }
    let repo = knowledge_architect_git::registered_worktrees(root).map_err(unverified)?;
    let mut roots = vec![root.to_path_buf(), repo.principal];
    for registration in repo.linked {
        if !registration.prunable && registration.verify(&repo.common).is_ok() {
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

/// Whether a session passes `--branch` and `--since`. A timestamp is in UTC and opens with its
/// date, so it compares with one as text.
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

/// Whether `cwd` is the worktree or below it, with links resolved. One that holds `..` counts as
/// outside.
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

/// The path with its links resolved as far as it exists and the rest as written, since a feature
/// worktree is removed once its branch has landed. `None` where nothing of it exists or a missing
/// part is `..`.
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

/// The index of the entry where `show` starts.
pub(super) fn start(entries: &[&Entry], from: &ShowFrom) -> Option<usize> {
    match from {
        ShowFrom::Text(text) => entries
            .iter()
            .position(|e| e.label.owner_typed() && contains_words(&e.text, text)),
        ShowFrom::Line(line) => entries.iter().position(|e| e.line >= *line),
    }
}

/// How many entries `show` prints, from the first. The first one cannot end a range by text, so
/// that the same words can start and end it.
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

/// The session that `arg` names by its handle or by a prefix of its id that fits no other.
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

/// The agent whose id starts with `name`. A whole id wins over longer ones that begin alike.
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

/// Whether `text` contains `words`. All white space but a line break counts as the same, since the
/// owner's message can hold a non-breaking space where the words have an ordinary one.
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
