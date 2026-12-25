//! Reads the sessions of both harnesses into one list. Each keeps its own line numbers and what its
//! reader noted.
use super::*;
use crate::inventory::Weight;
use crate::reader::codex;
use std::collections::{BTreeMap, HashSet};

pub(super) struct History {
    pub(super) sessions: Vec<Session>,
    pub(super) inventory: Inventory,
    claude: Option<Corpus>,
    codex: Vec<Inventory>,
    discovery: Inventory,
}

/// What a command will use of the sessions. The rest goes as soon as its file is read, per
/// `design@transcript@one-file-in-memory`.
pub(super) enum Keep<'a> {
    /// Entries of every session that the test accepts.
    Entries(&'a dyn Fn(&Entry) -> bool),
    /// Whole sessions that one of these names could mean, with the lines they came from.
    Sessions(&'a [&'a str]),
}

/// The text that every file with a session called `name` contains, which is the start of its id.
/// Take no more than the eight characters of a handle, or `#2` could name another session than in
/// `list`. `None` where the name holds a character that JSON can write in several ways.
fn id_start(name: &str) -> Option<&str> {
    let bare = name.split_once(':').map_or(name, |(_, bare)| bare);
    let id = bare.split_once('#').map_or(bare, |(id, _)| id);
    let start = id.char_indices().nth(8).map_or(id, |(end, _)| &id[..end]);
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
    (!start.is_empty() && start.chars().all(plain)).then_some(start)
}

/// Whether the file contains `start` anywhere. Its name cannot answer, since the file of a fork
/// opens with a copy of the earlier session under the old id. A file that cannot be read stays a
/// candidate.
fn mentions(path: &Path, start: &regex::bytes::Regex) -> bool {
    std::fs::read(path).map_or(true, |bytes| start.is_match(&bytes))
}

/// Whether the id of the Codex thread in the file begins with `start`. The first record holds it.
/// A file without one holds no session a name could mean.
fn codex_id_starts_with(path: &Path, start: &str) -> bool {
    let first = codex::store::records(path).ok().and_then(|mut r| r.next());
    matches!(first, Some(Ok(Some(record)))
        if record["payload"]["id"].as_str().is_some_and(|id| id.starts_with(start)))
}

impl Keep<'_> {
    /// Whether one of the names could mean the session once every session is known. A handle can
    /// still gain a provider then, so accept more than [`resolve`] and never less.
    fn may_name(names: &[&str], handle: &str, id: &str) -> bool {
        names.iter().any(|name| {
            let bare = name.split_once(':').map_or(*name, |(_, bare)| bare);
            handle == *name || handle == bare || (!bare.is_empty() && id.starts_with(bare))
        })
    }

    fn claude(&self, corpus: &mut Corpus) {
        match self {
            Keep::Entries(test) => {
                corpus.release_last_lines();
                for s in corpus.last_sessions() {
                    thin(&mut s.entries, &mut s.cuts, test);
                    for agent in &mut s.subagents {
                        thin(&mut agent.entries, &mut s.cuts, test);
                    }
                }
            }
            Keep::Sessions(names) => {
                let wanted = corpus
                    .last_sessions()
                    .iter()
                    .any(|s| Self::may_name(names, &s.handle, &s.session_id));
                if !wanted {
                    corpus.release_last_lines();
                    for s in corpus.last_sessions() {
                        s.entries = Vec::new();
                    }
                }
            }
        }
    }

    /// The session a child belongs to is known only once every thread is read, so keep children.
    fn codex(&self, thread: &mut codex::Thread, children: bool) {
        let s = &mut thread.session;
        match self {
            Keep::Entries(test) => thin(&mut s.entries, &mut s.cuts, test),
            Keep::Sessions(names) => {
                let child = children && thread.parent.is_some();
                if !child && !Self::may_name(names, &s.handle, &s.session_id) {
                    s.entries = Vec::new();
                }
            }
        }
    }
}

/// Move the sessions into the form that both harnesses share. The files and their lines stay in the
/// corpus, where `focus` needs them.
fn extract(corpus: &mut Corpus) -> Vec<Session> {
    let dir = &corpus.dir;
    let relative = |path: &Path| path.strip_prefix(dir).unwrap_or(path).display().to_string();
    corpus
        .sessions
        .iter_mut()
        .map(|s| Session {
            session_id: s.session_id.clone(),
            handle: s.handle.clone(),
            file: relative(&corpus.files[s.file].path),
            forked_from: s.forked_from.take(),
            continued_by: s.continued_by.take(),
            entries: std::mem::take(&mut s.entries),
            subagents: std::mem::take(&mut s.subagents)
                .into_iter()
                .map(|a| Child {
                    file: relative(&a.file.path),
                    agent_id: short(&a.agent_id),
                    full_id: a.agent_id,
                    agent_type: a.agent_type,
                    description: a.description,
                    entries: a.entries,
                })
                .collect(),
            counted_subagents: s.counted_subagents,
            branches: std::mem::take(&mut s.branches),
            cwds: std::mem::take(&mut s.cwds),
            first_timestamp: std::mem::take(&mut s.first_timestamp),
            last_timestamp: std::mem::take(&mut s.last_timestamp),
            compactions: s.compactions,
            cuts: std::mem::take(&mut s.cuts),
        })
        .collect()
}

impl History {
    pub(super) fn read(
        environment: &Environment,
        root: &Path,
        all: bool,
        children: Children<'_>,
        keep: &Keep<'_>,
    ) -> Result<Self, String> {
        Self::read_files(environment, root, all, children, keep, None)
    }

    /// The history with the session that `name` means, or with the reason why it means none. Only
    /// the files that could hold it are parsed, unless they give no answer. The `#n` in its
    /// `forked_from` and `continued_by` can be wrong, since the files that decide it may not have
    /// been read. Nobody prints them from here.
    pub(super) fn find(
        environment: &Environment,
        root: &Path,
        all: bool,
        children: Children<'_>,
        name: &str,
    ) -> Result<(Self, Result<usize, String>), String> {
        let names = [name];
        let keep = Keep::Sessions(&names);
        if let Some(start) = id_start(name) {
            if let Ok(few) = Self::read_files(environment, root, all, children, &keep, Some(start))
            {
                if let Ok(chosen) = resolve(&few.sessions, name) {
                    return Ok((few, Ok(chosen)));
                }
            }
        }
        // A refusal reports on every file, since the session can be in one that failed.
        let index = Self::read(environment, root, all, children, &keep)?;
        let chosen = resolve(&index.sessions, name);
        Ok((index, chosen))
    }

    /// Read every file, or, given the start of an id, those that could hold such a session.
    fn read_files(
        environment: &Environment,
        root: &Path,
        all: bool,
        children: Children<'_>,
        keep: &Keep<'_>,
        start: Option<&str>,
    ) -> Result<Self, String> {
        // A chosen Claude session gets its children once it is resolved.
        let surveyed = match keep {
            Keep::Entries(_) => children,
            Keep::Sessions(_) => Children::Skip,
        };
        // A Codex child names its parent, so all are read before any is placed.
        let children = !matches!(children, Children::Skip);
        let roots = (!all).then(|| project_roots(root)).transpose()?;
        let pattern = start.map(|s| regex::bytes::Regex::new(&regex::escape(s)).expect("plain"));
        let candidate = |path: &Path| pattern.as_ref().is_none_or(|p| mentions(path, p));
        let claude = transcript_dir(environment).and_then(|dir| {
            read_index(&dir, roots.as_deref(), surveyed, candidate, |c| {
                keep.claude(c)
            })
        });
        let mut discovery = Inventory::default();
        let mut threads = BTreeMap::new();
        let mut codex_store = false;
        if let Some(home) = codex::store::home(environment) {
            match codex::store::files(&home) {
                Ok(None) => {}
                Ok(Some(mut paths)) => {
                    codex_store = true;
                    // The agents of a thread and the notes about it can come from any other file.
                    if start.is_some_and(|s| !paths.iter().any(|p| codex_id_starts_with(p, s))) {
                        paths.clear();
                    }
                    for path in paths {
                        let found = codex::read(&path, &home, |cwd| {
                            roots
                                .as_ref()
                                .is_none_or(|r| r.iter().any(|base| cwd_inside(cwd, base)))
                        });
                        match found {
                            Ok(Some(mut t)) => {
                                // Two files can hold one thread, such as an active and an
                                // archived copy. We cannot tell which is whole, so read both.
                                let id = t.session.session_id.clone();
                                let mut key = id.clone();
                                for n in 2.. {
                                    if !threads.contains_key(&key) {
                                        break;
                                    }
                                    key = format!("{id}#{n}");
                                }
                                if key != id {
                                    t.session.handle = format!("codex:{key}");
                                    discovery.note(
                                        "Codex",
                                        "another file of the same thread, read as well",
                                        t.session.handle.clone(),
                                        Weight::Named,
                                    );
                                }
                                keep.codex(&mut t, children);
                                threads.insert(key, t);
                            }
                            Ok(None) => {}
                            Err(reason) => {
                                let name = path.strip_prefix(&home).unwrap_or(&path);
                                discovery
                                    .unreadable
                                    .push((name.display().to_string(), reason));
                            }
                        }
                    }
                }
                Err(reason) if claude.is_err() => return Err(reason),
                Err(reason) => discovery
                    .unreadable
                    .push(("the history of Codex".to_string(), reason)),
            }
        }
        let mut claude = match claude {
            Ok(c) => Some(c),
            Err(error) if !codex_store => return Err(error),
            Err(_)
                if crate::reader::claude::config_dir(environment).is_ok_and(|d| {
                    d.join("projects")
                        .symlink_metadata()
                        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
                }) =>
            {
                None
            }
            Err(reason) => {
                discovery
                    .unreadable
                    .push(("the history of Claude Code".to_string(), reason));
                None
            }
        };
        let mut inventory = Inventory::default();
        let mut sessions = Vec::new();
        if let Some(c) = &mut claude {
            inventory.merge(&c.inventory);
            sessions = extract(c);
        }
        let mut codex = Vec::new();
        for t in attach(threads, children, &mut discovery) {
            inventory.merge(&t.inventory);
            codex.push(t.inventory);
            sessions.push(t.session);
        }
        inventory.merge(&discovery);
        qualify(&mut sessions);
        Ok(Self {
            sessions,
            inventory,
            claude,
            codex,
            discovery,
        })
    }

    pub(super) fn note_branch_gaps(&mut self, branch: &Option<String>) {
        if branch.is_some() {
            for s in &self.sessions {
                if s.branches.is_empty() && s.handle.starts_with("codex:") {
                    let at = s.file.clone();
                    self.inventory
                        .note("Codex", "missing branch evidence", at, Weight::Named);
                }
            }
        }
    }

    /// The chosen session with its agents and the inventory of its own files.
    pub(super) fn focus(
        mut self,
        chosen: usize,
        children: Children<'_>,
    ) -> Result<(Session, Inventory), String> {
        let mut session = self.sessions.swap_remove(chosen);
        let count = self.claude.as_ref().map_or(0, |c| c.sessions.len());
        let inventory = if chosen < count {
            let index = self.claude.take().expect("selected Claude file");
            let ordinal = index.sessions[chosen].ordinal;
            let mut focused = index.focus(chosen, children)?;
            session.subagents = extract(&mut focused).swap_remove(ordinal).subagents;
            focused.inventory
        } else {
            // A file that failed or lost its parent can be an agent of this session.
            let mut inventory = self.codex.swap_remove(chosen - count);
            inventory.merge(&self.discovery);
            inventory
        };
        Ok((session, inventory))
    }
}

/// Give each agent to the session that its chain of parents ends in. One whose parent is missing
/// stays alone and is named. Without `children` the others are dropped. Do not guess a parent from
/// the directory, the order or an id that begins alike.
fn attach(
    mut threads: BTreeMap<String, codex::Thread>,
    children: bool,
    gaps: &mut Inventory,
) -> Vec<codex::Thread> {
    let mut links = Vec::new();
    for (id, thread) in &threads {
        let Some(parent) = thread.parent.as_ref() else {
            continue;
        };
        let mut seen = HashSet::from([id]);
        let mut at = parent;
        loop {
            if !seen.insert(at) || !threads.contains_key(at) {
                let at = thread.session.file.clone();
                gaps.note("Codex", "unresolved parent", at, Weight::Named);
                break;
            }
            if let Some(next) = &threads[at].parent {
                at = next;
            } else {
                links.push((id.clone(), at.clone(), parent.clone()));
                break;
            }
        }
    }
    for (id, root, parent) in links {
        let child = threads.remove(&id).expect("known child");
        if children {
            let t = threads.get_mut(&root).expect("top level");
            t.inventory.merge(&child.inventory);
            t.session.cuts.extend(child.session.cuts);
            t.session.subagents.push(Child {
                file: child.session.file,
                agent_id: id.clone(),
                full_id: id,
                agent_type: "codex".into(),
                description: format!("parent {parent}"),
                entries: child.session.entries,
            });
        }
    }
    threads.into_values().collect()
}

/// Put `claude:` before a handle that a Codex thread's id begins with too, so that a name still
/// fits one session.
fn qualify(sessions: &mut [Session]) {
    let prefixes: HashSet<_> = sessions
        .iter()
        .filter(|s| s.handle.starts_with("codex:"))
        .map(|s| short(&s.session_id))
        .collect();
    let qualify = |handle: &mut String| {
        if prefixes.contains(handle) {
            handle.insert_str(0, "claude:");
        }
    };
    for s in sessions {
        qualify(&mut s.handle);
        if let Some(h) = &mut s.forked_from {
            qualify(h);
        }
        if let Some(h) = &mut s.continued_by {
            qualify(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn stored(dir: &Path) -> Vec<PathBuf> {
        ["one", "two"]
            .iter()
            .map(|id| {
                let row = |uuid: &str, parent: Value, kind: &str| {
                    json!({"type":"user","uuid":uuid,"sessionId":id,"parentUuid":parent,
                        "message":{"content":uuid},"origin":{"kind":kind}})
                    .to_string()
                };
                let path = dir.join(format!("{id}.jsonl"));
                let text = [row("a", Value::Null, "human"), row("b", json!("a"), "peer")];
                std::fs::write(&path, text.join("\n")).unwrap();
                path
            })
            .collect()
    }

    /// A survey holds no line of a file it has finished, and only the entries asked for.
    #[test]
    fn a_survey_lets_go_of_each_file() {
        let scratch = tempfile::TempDir::with_prefix("klarch-transcript-").unwrap();
        let keep = Keep::Entries(&|e| e.label.owner_typed());
        let paths = stored(scratch.path());
        let children = scratch.path().join("two/subagents");
        std::fs::create_dir_all(&children).unwrap();
        std::fs::copy(&paths[1], children.join("agent-x.jsonl")).unwrap();
        let mut held = Vec::new();
        let corpus = Corpus::read_each(scratch.path(), &paths, Children::All, |c| {
            keep.claude(c);
            let agents = c.sessions.iter().flat_map(|s| &s.subagents);
            let files = c.files.iter().chain(agents.map(|a| &a.file));
            held.push(files.map(|f| f.lines.len()).sum::<usize>());
        });
        assert_eq!(held, [0, 0]);
        let kept: Vec<usize> = corpus.sessions.iter().map(|s| s.entries.len()).collect();
        assert_eq!(kept, [1, 1]);
    }

    /// Two files held together can exceed the memory. The second one changes while the first is
    /// handled, so its new text shows that it was opened afterwards.
    #[test]
    fn the_next_file_is_read_after_the_last_is_finished() {
        let scratch = tempfile::TempDir::with_prefix("klarch-transcript-").unwrap();
        let paths = stored(scratch.path());
        let corpus = Corpus::read_each(scratch.path(), &paths, Children::Skip, |c| {
            if c.files.len() == 1 {
                let text = std::fs::read_to_string(&paths[1]).unwrap();
                std::fs::write(&paths[1], text.replace("two", "new")).unwrap();
            }
        });
        assert_eq!(corpus.sessions[1].session_id, "new");
    }

    /// `show` needs the lines of every session that the name could mean. It must refuse one whose
    /// lines are gone, since it would look empty.
    #[test]
    fn a_named_session_keeps_its_lines() {
        let scratch = tempfile::TempDir::with_prefix("klarch-transcript-").unwrap();
        let paths = stored(scratch.path());
        for name in ["two", "claude:two", "tw"] {
            let read = || {
                Corpus::read_each(scratch.path(), &paths, Children::Skip, |c| {
                    Keep::Sessions(&[name]).claude(c);
                })
            };
            assert!(read().focus(0, Children::Skip).is_err(), "{name}");
            let focused = read().focus(1, Children::Skip).unwrap();
            assert_eq!(focused.sessions[0].entries.len(), 2, "{name}");
        }
    }
}
