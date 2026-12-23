//! Combine captured provider histories before selecting a session.
//! Keep each reader's source coordinates and its own diagnostics.
use super::*;
use crate::reader::{codex, thin, Child};
use std::collections::{BTreeMap, HashSet};

pub(super) struct History {
    pub(super) sessions: Vec<Session>,
    pub(super) inventory: Inventory,
    claude: Option<(Corpus, Vec<(PathBuf, usize)>)>,
    codex: Vec<Inventory>,
    discovery: Inventory,
}

/// What a verb will use of the histories. The rest goes as soon as its file is read, per
/// `design@transcript@one-file-in-memory`.
pub(super) enum Keep<'a> {
    /// Entries of every session that the test accepts.
    Entries(&'a dyn Fn(&Entry) -> bool),
    /// Whole sessions that one of these names could mean, with the lines they came from.
    Sessions(&'a [&'a str]),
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

/// Move events into the shared representation. Leave the file indices
/// and captured bytes in place for a file-local show.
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
                    agent_type: a.agent_type,
                    description: a.description,
                    entries: a.entries,
                })
                .collect(),
            branches: std::mem::take(&mut s.branches),
            cwds: std::mem::take(&mut s.cwds),
            first_timestamp: std::mem::take(&mut s.first_timestamp),
            last_timestamp: std::mem::take(&mut s.last_timestamp),
            compactions: s.compactions,
            cuts: std::mem::take(&mut s.cuts),
        })
        .collect()
}

fn merge(into: &mut Inventory, other: &Inventory) {
    into.files += other.files;
    into.versions.extend(other.versions.iter().cloned());
    into.malformed.extend(other.malformed.iter().cloned());
    into.unlabelled += other.unlabelled;
    into.repeated_uuids += other.repeated_uuids;
    for (k, (count, at)) in &other.unknown {
        into.unknown.entry(k.clone()).or_insert((0, at.clone())).0 += count;
    }
}

impl History {
    pub(super) fn read(
        root: &Path,
        all: bool,
        children: bool,
        keep: &Keep<'_>,
    ) -> Result<Self, String> {
        // A chosen Claude session gets its children once it is resolved.
        let surveyed = children && matches!(keep, Keep::Entries(_));
        let roots = (!all).then(|| project_roots(root)).transpose()?;
        let claude = transcript_dir()
            .and_then(|dir| read_index(&dir, roots.as_deref(), surveyed, |c| keep.claude(c)));
        let mut discovery = Inventory::default();
        let mut threads = BTreeMap::new();
        let mut duplicates = HashSet::new();
        let mut codex_store = false;
        if let Some(home) = codex::store::home() {
            match codex::store::files(&home) {
                Ok(None) => {}
                Ok(Some(paths)) => {
                    codex_store = true;
                    for path in paths {
                        let found = codex::read(&path, &home, |cwd| {
                            roots
                                .as_ref()
                                .is_none_or(|r| r.iter().any(|base| cwd_inside(cwd, base)))
                        });
                        match found {
                            Ok(Some(mut t)) => {
                                keep.codex(&mut t, children);
                                let id = t.session.session_id.clone();
                                if let std::collections::btree_map::Entry::Vacant(slot) =
                                    threads.entry(id.clone())
                                {
                                    slot.insert(t);
                                } else {
                                    duplicates.insert(id.clone());
                                    discovery.note_unknown("Codex", "duplicate thread id", id);
                                }
                            }
                            Ok(None) => {}
                            Err(_) => discovery.note_unknown(
                                "Codex",
                                "unreadable history",
                                "local store".into(),
                            ),
                        }
                    }
                }
                Err(reason) if claude.is_err() => return Err(reason),
                Err(reason) => discovery.note_unknown("Codex", &reason, "local store".into()),
            }
        }
        threads.retain(|id, _| !duplicates.contains(id));
        let mut claude = match claude {
            Ok(c) => Some(c),
            Err(error) if !codex_store => return Err(error),
            Err(_)
                if crate::reader::claude::config_dir().is_ok_and(|d| {
                    d.join("projects")
                        .symlink_metadata()
                        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
                }) =>
            {
                None
            }
            Err(_) => {
                discovery.note_unknown("Claude", "unavailable history", "local store".into());
                None
            }
        };
        let mut inventory = Inventory::default();
        let mut sessions = Vec::new();
        if let Some((c, _)) = &mut claude {
            merge(&mut inventory, &c.inventory);
            sessions = extract(c);
        }
        let mut codex = Vec::new();
        for t in attach(threads, children, &mut discovery) {
            merge(&mut inventory, &t.inventory);
            codex.push(t.inventory);
            sessions.push(t.session);
        }
        merge(&mut inventory, &discovery);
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
                    self.inventory
                        .note_unknown("Codex", "missing branch evidence", s.file.clone());
                }
            }
        }
    }

    pub(super) fn focus(
        mut self,
        chosen: usize,
        children: bool,
    ) -> Result<(Session, Inventory), String> {
        let mut session = self.sessions.swap_remove(chosen);
        let count = self.claude.as_ref().map_or(0, |(c, _)| c.sessions.len());
        let mut inventory = if chosen < count {
            let (index, omitted) = self.claude.take().expect("selected Claude file");
            let ordinal = index.sessions[chosen].ordinal;
            let mut focused = index.focus(chosen, children)?;
            note_no_cwd(&mut focused, &omitted);
            session.subagents = extract(&mut focused).swap_remove(ordinal).subagents;
            focused.inventory
        } else {
            self.codex.swap_remove(chosen - count)
        };
        merge(&mut inventory, &self.discovery);
        Ok((session, inventory))
    }
}

/// Resolve nested children by their full parent ids. Never guess a
/// parent by directory, ordering or a shared start of an identifier.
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
                gaps.note_unknown("Codex", "unresolved parent", thread.session.file.clone());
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
            merge(&mut t.inventory, &child.inventory);
            t.session.cuts.extend(child.session.cuts);
            t.session.subagents.push(Child {
                file: child.session.file,
                agent_id: id,
                agent_type: "codex".into(),
                description: format!("parent {parent}"),
                entries: child.session.entries,
            });
        }
    }
    threads.into_values().collect()
}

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

impl History {
    /// Survey each selected Claude file once, with the same captured bytes
    /// as focus. Several requested sessions can share one file.
    pub(super) fn review_inventories(
        &mut self,
        chosen: &HashSet<usize>,
    ) -> BTreeMap<usize, Inventory> {
        let mut results = BTreeMap::new();
        let count = self.claude.as_ref().map_or(0, |(c, _)| c.sessions.len());
        if let Some((corpus, omitted)) = self.claude.take() {
            let mut by_file: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for &i in chosen {
                if let Some(session) = corpus.sessions.get(i) {
                    by_file.entry(session.file).or_default().push(i);
                }
            }
            for (file, captured) in corpus.files.into_iter().enumerate() {
                if let Some(indices) = by_file.get(&file) {
                    let mut focused = Corpus::of_files(&corpus.dir, vec![captured]);
                    note_no_cwd(&mut focused, &omitted);
                    for &index in indices {
                        merge(results.entry(index).or_default(), &focused.inventory);
                    }
                }
            }
        }
        for &i in chosen {
            let inventory = results.entry(i).or_default();
            if i >= count {
                merge(inventory, &self.codex[i - count]);
                // Review pairs calls within its pinned lines. The whole-file
                // count changes during the call running this very review.
                inventory
                    .unknown
                    .remove(&("Codex".into(), codex::PENDING_CALL.into()));
            }
            merge(inventory, &self.discovery);
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The claim: a survey holds no line of a file it has finished, and only the entries asked
    /// for. Mutation checked: `release_last_lines` removed from `Keep::claude`; caught.
    #[test]
    fn a_survey_lets_go_of_each_file() {
        let scratch = tempfile::tempdir().unwrap();
        let keep = Keep::Entries(&|e| e.label.owner_typed());
        let paths = stored(scratch.path());
        let children = scratch.path().join("two/subagents");
        std::fs::create_dir_all(&children).unwrap();
        std::fs::copy(&paths[1], children.join("agent-x.jsonl")).unwrap();
        let mut held = Vec::new();
        let corpus = Corpus::read_each(scratch.path(), &paths, true, |c| {
            keep.claude(c);
            let agents = c.sessions.iter().flat_map(|s| &s.subagents);
            let files = c.files.iter().chain(agents.map(|a| &a.file));
            held.push(files.map(|f| f.lines.len()).sum::<usize>());
        })
        .unwrap();
        assert_eq!(held, [0, 0]);
        let kept: Vec<usize> = corpus.sessions.iter().map(|s| s.entries.len()).collect();
        assert_eq!(kept, [1, 1]);
    }

    /// The claim: a file is opened only once the file before it is finished, so their lines are
    /// never held together. The second file changes while the first is handled, and is read as it
    /// then is.
    #[test]
    fn the_next_file_is_read_after_the_last_is_finished() {
        let scratch = tempfile::tempdir().unwrap();
        let paths = stored(scratch.path());
        let corpus = Corpus::read_each(scratch.path(), &paths, false, |c| {
            if c.files.len() == 1 {
                let text = std::fs::read_to_string(&paths[1]).unwrap();
                std::fs::write(&paths[1], text.replace("two", "new")).unwrap();
            }
        })
        .unwrap();
        assert_eq!(corpus.sessions[1].session_id, "new");
    }

    /// The claim: `show` keeps the lines of the session a name could mean and no other, and
    /// refuses one it let go. A name can carry a provider or be a prefix.
    #[test]
    fn a_named_session_keeps_its_lines() {
        let scratch = tempfile::tempdir().unwrap();
        let paths = stored(scratch.path());
        for name in ["two", "claude:two", "tw"] {
            let read = || {
                Corpus::read_each(scratch.path(), &paths, false, |c| {
                    Keep::Sessions(&[name]).claude(c);
                })
                .unwrap()
            };
            assert!(read().focus(0, false).is_err(), "{name}");
            let focused = read().focus(1, false).unwrap();
            assert_eq!(focused.sessions[0].entries.len(), 2, "{name}");
        }
    }
}
