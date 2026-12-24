//! Session grouping, unique handles and attachment of child histories
//! for Claude. A file can hold several sessions with the same id.
use super::*;

/// What to do with the files of the agents a session started. They hold most of the bytes.
#[derive(Clone, Copy)]
pub(crate) enum Children<'a> {
    Skip,
    /// Count the files. Read them only where that is needed to place them.
    Count,
    All,
    /// The agents whose id starts with this.
    One(&'a str),
}

/// Count the agents whose session is known from the first line of their file. Return the files that
/// have to be read, because their session id holds several sessions or none.
fn count_agents(sessions: &mut [Session], paths: Vec<PathBuf>) -> Vec<PathBuf> {
    if let [session] = sessions {
        session.counted_subagents = paths.len();
        return Vec::new();
    }
    let mut unplaced = Vec::new();
    for path in paths {
        let first = first_chain_line(&path).ok().flatten();
        let id = first.as_ref().and_then(|(_, v)| str_field(v, "sessionId"));
        let mut holders = sessions
            .iter_mut()
            .filter(|s| Some(s.session_id.as_str()) == id);
        match (holders.next(), holders.next()) {
            (Some(session), None) => session.counted_subagents += 1,
            _ => unplaced.push(path),
        }
    }
    unplaced
}

/// The id of the agent that wrote a file named `agent-<id>.jsonl`.
fn agent_id(path: &Path) -> &str {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    stem.strip_prefix("agent-").unwrap_or(stem)
}

/// An attached subagent file.
pub(crate) struct Subagent {
    pub(crate) file: File,
    pub(crate) agent_id: String,
    pub(crate) agent_type: String,
    pub(crate) description: String,
    tool_use_id: Option<String>,
    pub(crate) entries: Vec<Entry>,
}

/// One session: a run of chain lines of one top-level file, with its subagent files.
pub(crate) struct Session {
    pub(crate) session_id: String,
    pub(crate) handle: String,
    /// The adjacent handles joined by a recorded fork and a chain edge.
    pub(crate) forked_from: Option<String>,
    pub(crate) continued_by: Option<String>,
    /// The top-level file, shared by every session cut from it.
    pub(crate) file: usize,
    /// The session's place among the sessions of its file, from 0.
    pub(crate) ordinal: usize,
    pub(crate) entries: Vec<Entry>,
    pub(crate) subagents: Vec<Subagent>,
    /// How many subagent files belong to the session and were only counted.
    pub(crate) counted_subagents: usize,
    pub(crate) branches: Vec<String>,
    /// Each distinct `cwd` of the session's lines, in the order first met: a session that moves into
    /// a feature worktree by `cd` can write a `gitBranch` that does not name its branch, and `cwd` follows it.
    pub(crate) cwds: Vec<String>,
    pub(crate) first_timestamp: String,
    pub(crate) last_timestamp: String,
    pub(crate) compactions: usize,
    /// The cuts of the entries let go, in the order of the lines.
    pub(crate) cuts: Vec<Cut>,
}

/// Every session of a set of top-level files, with the inventory of what was read.
pub(crate) struct Corpus {
    pub(crate) dir: PathBuf,
    pub(crate) files: Vec<File>,
    pub(crate) sessions: Vec<Session>,
    pub(crate) inventory: Inventory,
    /// The subagent files read whose top-level file holds no session to attach them to: surveyed
    /// and labelled, and held here so the line-kind inventory counts them.
    pub(crate) unattached: Vec<Subagent>,
    /// How many sessions of each handle's 8 characters were cut so far, over every file read: a
    /// handle's `#n` counts across files and across `sessionId`s, so every handle names one
    /// session.
    ids: HashMap<String, usize>,
    /// Every handle given so far, over every file read.
    handles: HashSet<String>,
}

/// Check the declared relationship against the actual boundary in this
/// file. A session id can name both a copied run and an unrelated root.
fn fork_boundaries(file: &File, runs: &[(String, Vec<usize>)]) -> Vec<usize> {
    let mut forks = HashSet::new();
    for line in &file.lines {
        let Raw::Json(v) = line else { continue };
        if str_field(v, "type") != Some("derived-from") || v["v"] != 1 {
            continue;
        }
        let Some(child) = str_field(v, "sessionId") else {
            continue;
        };
        for source in v["sessions"].as_array().into_iter().flatten() {
            if str_field(source, "type") == Some("claude_code_session")
                && str_field(source, "via") == Some("fork")
            {
                if let Some(parent) = str_field(source, "id") {
                    forks.insert((parent, child));
                }
            }
        }
    }
    runs.windows(2)
        .enumerate()
        .filter_map(|(i, pair)| {
            let (old, before) = &pair[0];
            let (new, after) = &pair[1];
            if old == new
                || old.is_empty()
                || new.is_empty()
                || !forks.contains(&(old.as_str(), new.as_str()))
            {
                return None;
            }
            let uuid = str_field(file.json(*before.last()?)?, "uuid")?;
            let parent = str_field(file.json(*after.first()?)?, "parentUuid")?;
            (!uuid.is_empty() && parent == uuid).then_some(i)
        })
        .collect()
}

impl Corpus {
    /// Read the files and keep everything.
    #[cfg(test)]
    pub(crate) fn read(dir: &Path, paths: &[PathBuf], children: Children<'_>) -> Corpus {
        Self::read_each(dir, paths, children, |_| {})
    }

    /// Read `paths`, top-level files under `dir`, and their subagent files as `children` says. Read
    /// them one at a time, and hand `finish` the corpus after each, whose last file is
    /// then complete. It can let go of what the caller will not use, since the lines of all the
    /// files together can exceed the memory of the machine, per
    /// `design@transcript@one-file-in-memory`. A file that cannot be read is noted and passed over.
    pub(crate) fn read_each(
        dir: &Path,
        paths: &[PathBuf],
        children: Children<'_>,
        mut finish: impl FnMut(&mut Corpus),
    ) -> Corpus {
        let mut corpus = Corpus::of_files(dir, Vec::new());
        for path in paths {
            match File::read(path) {
                Ok(file) => {
                    let index = corpus.add(file);
                    corpus.attach_subagents(index, children);
                    finish(&mut corpus);
                }
                Err(e) => corpus.note_unreadable(path, e.to_string()),
            }
        }
        corpus
    }

    fn note_unreadable(&mut self, path: &Path, reason: String) {
        let name = self.name(path);
        self.inventory.unreadable.push((name, reason));
    }

    /// Note the files the search for the project's files had to leave out.
    pub(crate) fn note_left_out(&mut self, found: ProjectFiles) {
        for (path, reason) in found.unreadable {
            self.note_unreadable(&path, reason);
        }
        for (path, line) in found.no_cwd {
            let name = self.name(&path);
            self.inventory.note_no_cwd(&name, line);
        }
    }

    /// The sessions of the last file read.
    pub(crate) fn last_sessions(&mut self) -> &mut [Session] {
        let last = self.files.len().saturating_sub(1);
        let start = self.sessions.partition_point(|s| s.file < last);
        &mut self.sessions[start..]
    }

    /// Let go of the lines of the last file read. Its sessions keep their entries, and
    /// [`Corpus::focus`] refuses them.
    pub(crate) fn release_last_lines(&mut self) {
        if let Some(file) = self.files.last_mut() {
            file.lines = Vec::new();
        }
        for agent in self
            .last_sessions()
            .iter_mut()
            .flat_map(|s| &mut s.subagents)
        {
            agent.file.lines = Vec::new();
        }
        self.unattached.clear();
    }

    /// Recompute the file-local inventory from the same bytes used to
    /// resolve the handle. Only child files still need discovery.
    pub(crate) fn focus(mut self, chosen: usize, children: Children<'_>) -> Result<Self, String> {
        let file = self
            .sessions
            .get(chosen)
            .ok_or("unknown session index")?
            .file;
        let captured = self.files.swap_remove(file);
        if captured.lines.is_empty() {
            return Err("the lines of this session were let go before it was chosen".into());
        }
        let mut corpus = Self::of_files(&self.dir, vec![captured]);
        corpus.attach_subagents(0, children);
        Ok(corpus)
    }

    /// The corpus of top-level files already read, under `dir`, each surveyed and cut into
    /// sessions in order, and no subagent file attached.
    pub(crate) fn of_files(dir: &Path, files: Vec<File>) -> Corpus {
        let mut corpus = Corpus {
            dir: dir.to_path_buf(),
            files: Vec::new(),
            sessions: Vec::new(),
            inventory: Inventory::default(),
            unattached: Vec::new(),
            ids: HashMap::new(),
            handles: HashSet::new(),
        };
        for file in files {
            corpus.add(file);
        }
        corpus
    }

    /// Survey a top-level file and cut it into sessions. Returns its index.
    fn add(&mut self, file: File) -> usize {
        let name = self.name(&file.path);
        self.inventory.survey(&file, &name, false);
        let index = self.files.len();
        self.files.push(file);
        self.cut(index);
        index
    }

    /// A path relative to the transcript directory, as the header names a location.
    pub(crate) fn name(&self, path: &Path) -> String {
        path.strip_prefix(&self.dir)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// Cut a top-level file into sessions, label them, and count what the labels could not place.
    fn cut(&mut self, index: usize) {
        let name = self.name(&self.files[index].path);
        let file = &self.files[index];
        let chain = file.chain();
        let mut runs: Vec<(String, Vec<usize>)> = Vec::new();
        let mut previous: Option<String> = None;
        for &i in &chain {
            let value = file.json(i).expect("a chain line is JSON");
            let session_id = str_field(value, "sessionId").unwrap_or("").to_string();
            // The cut of `design@transcript@transcript-session-split`. Each line is judged on its own, so
            // a line written before its parent cuts nothing.
            let root = value.get("parentUuid").is_none_or(Value::is_null)
                && str_field(value, "subtype") != Some("compact_boundary");
            let opens = match &previous {
                None => true,
                Some(prev) => *prev != session_id || root,
            };
            if opens {
                runs.push((session_id.clone(), Vec::new()));
            }
            runs.last_mut().expect("a run is open").1.push(i);
            previous = Some(session_id);
        }
        let boundaries = fork_boundaries(file, &runs);
        let start = self.sessions.len();
        for (ordinal, (session_id, lines)) in runs.into_iter().enumerate() {
            let short: String = session_id.chars().take(8).collect();
            // Counted per handle, so two `sessionId`s sharing their first 8 characters give two
            // handles, and a number already taken, as by a `sessionId` that holds `#`, is passed
            // over, so every handle names one session, per
            // `design@transcript@transcript-session-split`.
            let n = self.ids.entry(short.clone()).or_insert(0);
            let handle = loop {
                *n += 1;
                let handle = if *n == 1 {
                    short.clone()
                } else {
                    format!("{short}#{n}")
                };
                if self.handles.insert(handle.clone()) {
                    break handle;
                }
            };
            let mut ctx = Labelling {
                file,
                name: &name,
                in_subagent: false,
                inventory: &mut self.inventory,
                shell_inputs: HashSet::new(),
                commands: HashSet::new(),
            };
            let entries = ctx.label(&lines);
            let mut branches: Vec<String> = Vec::new();
            let mut cwds: Vec<String> = Vec::new();
            let mut compactions = 0;
            for &i in &lines {
                let value = file.json(i).expect("a chain line is JSON");
                if let Some(branch) = str_field(value, "gitBranch") {
                    if !branches.iter().any(|b| b == branch) {
                        branches.push(branch.to_string());
                    }
                }
                if let Some(cwd) = str_field(value, "cwd") {
                    if !cwds.iter().any(|c| c == cwd) {
                        cwds.push(cwd.to_string());
                    }
                }
                if str_field(value, "subtype") == Some("compact_boundary") {
                    compactions += 1;
                }
            }
            let timestamp = |i: &usize| {
                file.json(*i)
                    .and_then(|v| str_field(v, "timestamp"))
                    .unwrap_or("")
                    .to_string()
            };
            let first_timestamp = lines.first().map(timestamp).unwrap_or_default();
            let last_timestamp = lines.last().map(timestamp).unwrap_or_default();
            self.sessions.push(Session {
                session_id,
                handle,
                forked_from: None,
                continued_by: None,
                file: index,
                ordinal,
                entries,
                subagents: Vec::new(),
                counted_subagents: 0,
                branches,
                cwds,
                first_timestamp,
                last_timestamp,
                compactions,
                cuts: Vec::new(),
            });
        }
        for i in boundaries {
            let at = start + i;
            self.sessions[at].continued_by = Some(self.sessions[at + 1].handle.clone());
            self.sessions[at + 1].forked_from = Some(self.sessions[at].handle.clone());
        }
    }

    /// Attach each subagent file under `<file stem>/subagents/` of the top-level file at `index`.
    ///
    /// A subagent file goes to a session of its parent file whose `sessionId` its lines carry:
    /// where that id holds one session, to it; where several, to the one holding the `tool_use`
    /// item its `meta.json` names, searched through the top-level file and the other subagent
    /// files; otherwise to the last such session, or to the file's last session where no session
    /// carries its `sessionId`; and where its file holds no session, to `unattached`, per
    /// `design@transcript@transcript-session-split`.
    fn attach_subagents(&mut self, index: usize, children: Children<'_>) {
        let path = self.files[index].path.clone();
        let (Some(stem), false) = (path.file_stem(), matches!(children, Children::Skip)) else {
            return;
        };
        let base = path.with_file_name(stem).join("subagents");
        let mut paths = Vec::new();
        // Most sessions started no agent and have no such directory.
        if base.symlink_metadata().is_ok() {
            let mut unreadable = Vec::new();
            collect_agent_files(&base, &mut paths, &mut unreadable);
            for (path, reason) in unreadable {
                self.note_unreadable(&path, reason);
            }
        }
        paths.sort();
        let start = self.sessions.partition_point(|s| s.file < index);
        match children {
            Children::Count => paths = count_agents(&mut self.sessions[start..], paths),
            // Among several sessions, placing one agent can take the calls of the others.
            Children::One(name) if self.sessions.len() == start + 1 => {
                paths.retain(|p| agent_id(p).starts_with(name));
            }
            _ => {}
        }
        let mut agents = Vec::new();
        for agent_path in paths {
            let file = match File::read(&agent_path) {
                Ok(file) => file,
                Err(e) => {
                    self.note_unreadable(&agent_path, e.to_string());
                    continue;
                }
            };
            let name = self.name(&agent_path);
            self.inventory.survey(&file, &name, true);
            let meta = std::fs::read(agent_path.with_extension("meta.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
            let meta_str = |key: &str| {
                meta.as_ref()
                    .and_then(|m| str_field(m, key))
                    .map(str::to_string)
            };
            let agent_id = agent_id(&agent_path).to_string();
            let chain = file.chain();
            let session_id = chain
                .first()
                .and_then(|&i| file.json(i))
                .and_then(|v| str_field(v, "sessionId"))
                .unwrap_or("")
                .to_string();
            let mut ctx = Labelling {
                file: &file,
                name: &name,
                in_subagent: true,
                inventory: &mut self.inventory,
                shell_inputs: HashSet::new(),
                commands: HashSet::new(),
            };
            let mut entries = ctx.label(&chain);
            if let Some(entry) = fork_context(&file, &self.files[index]) {
                // A fork's file opens with a copy of the parent's call that dispatched it and
                // of that call's result, which the parent's file shows: shown again here, they
                // would read as a call the fork made.
                if let Some(id) = meta_str("toolUseId") {
                    entries.retain(|e| {
                        !(matches!(e.label, Label::Tool(..))
                            && e.tool_use_id.as_deref() == Some(id.as_str()))
                    });
                }
                entries.insert(0, entry);
            }
            agents.push((
                session_id,
                Subagent {
                    agent_id,
                    agent_type: meta_str("agentType").unwrap_or_default(),
                    description: meta_str("description").unwrap_or_default(),
                    tool_use_id: meta_str("toolUseId"),
                    entries,
                    file,
                },
            ));
        }
        // Which session holds each tool call, the top-level file's and every subagent's.
        let mut call_owner: HashMap<String, usize> = HashMap::new();
        for (s, session) in self.sessions.iter().enumerate() {
            if session.file != index {
                continue;
            }
            for entry in &session.entries {
                if let (Label::Tool(_, ToolEvent::Call), Some(id)) =
                    (&entry.label, &entry.tool_use_id)
                {
                    call_owner.insert(id.clone(), s);
                }
            }
        }
        let mut placed: Vec<(usize, Subagent)> = Vec::new();
        let mut pending = agents;
        // A nested agent is dispatched from another subagent's file, so placing it may wait
        // on that agent's placement; each pass places at least one, or the rest go last.
        loop {
            let mut progress = false;
            let mut rest = Vec::new();
            for (session_id, agent) in pending {
                let candidates: Vec<usize> = (0..self.sessions.len())
                    .filter(|&s| {
                        self.sessions[s].file == index && self.sessions[s].session_id == session_id
                    })
                    .collect();
                let target = match candidates.as_slice() {
                    [] => None,
                    [one] => Some(*one),
                    _ => agent
                        .tool_use_id
                        .as_ref()
                        .and_then(|id| call_owner.get(id).copied()),
                };
                match target {
                    Some(s) => {
                        for entry in &agent.entries {
                            if let (Label::Tool(_, ToolEvent::Call), Some(id)) =
                                (&entry.label, &entry.tool_use_id)
                            {
                                call_owner.insert(id.clone(), s);
                            }
                        }
                        placed.push((s, agent));
                        progress = true;
                    }
                    None => rest.push((session_id, agent)),
                }
            }
            pending = rest;
            if pending.is_empty() || !progress {
                break;
            }
        }
        for (session_id, agent) in pending {
            let last = (0..self.sessions.len()).rev().find(|&s| {
                self.sessions[s].file == index && self.sessions[s].session_id == session_id
            });
            let last = last.or_else(|| {
                (0..self.sessions.len())
                    .rev()
                    .find(|&s| self.sessions[s].file == index)
            });
            match last {
                Some(s) => placed.push((s, agent)),
                None => self.unattached.push(agent),
            }
        }
        for (s, agent) in placed {
            self.sessions[s].subagents.push(agent);
        }
    }
}
