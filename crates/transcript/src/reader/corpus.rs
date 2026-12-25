//! Cuts the files of Claude Code into sessions, names each and gives it its agents, per
//! `design@transcript@transcript-session-split`. One file can hold several sessions with the same
//! id.
use super::*;

/// What to do with the files of the agents that a session started. They hold most of the bytes.
#[derive(Clone, Copy)]
pub(crate) enum Children<'a> {
    Skip,
    /// Count the files. Open one only where the main file holds several sessions or none.
    Count,
    All,
    /// The agents whose id starts with this.
    One(&'a str),
}

/// Count the agents whose session the first chain line of their file tells. Return the files that
/// have to be read, because several sessions or none have that id.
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

/// Add what a second file of the same agent holds and the first does not. What stays first is the
/// file with a `.meta.json`, since the title takes the type and the description from it.
///
/// Compare the text beside the `uuid`. One line can give several entries, and if two files disagree
/// about a line, a reader should see both.
fn join_files(agent: &mut Subagent, mut second: Subagent, dir: &Path) {
    if agent.agent_type.is_empty() && !second.agent_type.is_empty() {
        std::mem::swap(agent, &mut second);
    }
    fn key(e: &Entry) -> (Option<&str>, &str) {
        (e.event_id.as_deref(), &e.text)
    }
    let known: HashSet<_> = agent.entries.iter().map(key).collect();
    second.entries.retain(|e| !known.contains(&key(e)));
    let path = &second.file.path;
    let file = path.strip_prefix(dir).unwrap_or(path).display().to_string();
    for entry in &mut second.entries {
        entry.other_file.get_or_insert_with(|| file.clone());
    }
    agent.entries.append(&mut second.entries);
}

/// The file of an agent, with what the `.meta.json` beside it says.
pub(crate) struct Subagent {
    pub(crate) file: File,
    pub(crate) agent_id: String,
    pub(crate) agent_type: String,
    pub(crate) description: String,
    tool_use_id: Option<String>,
    pub(crate) entries: Vec<Entry>,
}

/// One session, which is a run of chain lines in a main file.
pub(crate) struct Session {
    pub(crate) session_id: String,
    pub(crate) handle: String,
    /// The handles of the sessions before and after it in the file, where a recorded fork joins
    /// them.
    pub(crate) forked_from: Option<String>,
    pub(crate) continued_by: Option<String>,
    /// The index of its main file in [`Corpus::files`], which other sessions can share.
    pub(crate) file: usize,
    /// The session's place among the sessions of its file, from 0.
    pub(crate) ordinal: usize,
    pub(crate) entries: Vec<Entry>,
    pub(crate) subagents: Vec<Subagent>,
    /// How many subagent files belong to the session and were only counted.
    pub(crate) counted_subagents: usize,
    pub(crate) branches: Vec<String>,
    /// Each distinct `cwd`, in the order met. After a move by `cd` into a feature worktree,
    /// `gitBranch` can name another branch, and `cwd` still tells.
    pub(crate) cwds: Vec<String>,
    pub(crate) first_timestamp: String,
    pub(crate) last_timestamp: String,
    pub(crate) compactions: usize,
    /// The cuts of the entries let go, in the order of the lines.
    pub(crate) cuts: Vec<Cut>,
}

/// The sessions of some main files, with what was met while reading them.
pub(crate) struct Corpus {
    pub(crate) dir: PathBuf,
    pub(crate) files: Vec<File>,
    pub(crate) sessions: Vec<Session>,
    pub(crate) inventory: Inventory,
    /// The agents whose main file holds no session. They are kept for the inventory in `kinds.rs`.
    pub(crate) unattached: Vec<Subagent>,
    /// How many sessions have each handle of eight characters so far, over all files and ids. The
    /// next one gets the `#n` after that.
    ids: HashMap<String, usize>,
    /// Every handle given so far, over all files.
    handles: HashSet<String>,
}

/// The indices of the sessions that a fork continues. The ids alone do not tell, since one id can
/// name both a copied part and another conversation. So the file has to declare the fork, and the
/// next session has to continue the last copied line.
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

    /// Read main files under `dir` one at a time, with their agents as `children` says. Call
    /// `finish` after each, so that it can drop what the caller will not use. All files together
    /// can exceed the memory of the machine, per `design@transcript@one-file-in-memory`. A file
    /// that cannot be read is noted and passed over.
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

    /// Note the files that the search for the project had to leave out.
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

    /// Let go of the lines of the last file and of its agents. [`Corpus::focus`] then refuses its
    /// sessions.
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

    /// The file of the chosen session alone, with its own inventory. It uses the lines that were
    /// already read, since the file may have changed since. Only the agents are read now.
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

    /// Cut files that are already read into sessions, without their agents.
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

    /// Survey a main file and cut it into sessions. Returns its index.
    fn add(&mut self, file: File) -> usize {
        let name = self.name(&file.path);
        self.inventory.survey(&file, &name, false);
        let index = self.files.len();
        self.files.push(file);
        self.cut(index);
        index
    }

    /// A path as the header names it, relative to `dir`.
    pub(crate) fn name(&self, path: &Path) -> String {
        path.strip_prefix(&self.dir)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// Cut a main file into sessions and label their lines.
    fn cut(&mut self, index: usize) {
        let name = self.name(&self.files[index].path);
        let file = &self.files[index];
        let chain = file.chain();
        let mut runs: Vec<(String, Vec<usize>)> = Vec::new();
        let mut previous: Option<String> = None;
        for &i in &chain {
            let value = file.json(i).expect("a chain line is JSON");
            let session_id = str_field(value, "sessionId").unwrap_or("").to_string();
            // A compaction has no parent either and opens nothing. Judge each line on its own. One
            // that was written before its parent still names it.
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
            // Two sessions must never share a handle. So count by the eight characters and not by
            // the id, and pass over a number that is taken, since an id can hold a `#` itself.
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

    /// Give each agent of the file to the session whose id it carries.
    ///
    /// If several have that id, the one with the call that started the agent takes it. `.meta.json`
    /// names the call, which can also be in another agent's file. Without a call the last such
    /// session takes the agent. If none has the id, the last session of the file does.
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
            Children::Count => {
                let mut ids = HashSet::new();
                paths.retain(|p| ids.insert(agent_id(p).to_string()));
                paths = count_agents(&mut self.sessions[start..], paths);
            }
            // With several sessions, all are read. The call that places an agent can be in another
            // one's file.
            Children::One(name) if self.sessions.len() == start + 1 => {
                paths.retain(|p| agent_id(p).starts_with(name));
            }
            _ => {}
        }
        let mut agents: Vec<(String, Subagent)> = Vec::new();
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
                // The file opens with a copy of the call that started the fork, and of its result.
                // Shown here, they would look like something that the fork did.
                if let Some(id) = meta_str("toolUseId") {
                    entries.retain(|e| {
                        !(matches!(e.label, Label::Tool(..))
                            && e.tool_use_id.as_deref() == Some(id.as_str()))
                    });
                }
                entries.insert(0, entry);
            }
            let agent = Subagent {
                agent_id,
                agent_type: meta_str("agentType").unwrap_or_default(),
                description: meta_str("description").unwrap_or_default(),
                tool_use_id: meta_str("toolUseId"),
                entries,
                file,
            };
            // Claude Code once stored 54 agents of a session twice, per
            // `grounding@harnesses@session-files`.
            match agents
                .iter_mut()
                .find(|(_, a)| a.agent_id == agent.agent_id)
            {
                Some((_, first)) => join_files(first, agent, &self.dir),
                None => agents.push((session_id, agent)),
            }
        }
        // Which session holds each call, whether its own file or an agent's has it.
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
        // An agent that another one started has to wait until that one is placed. Go round for as
        // long as that helps.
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
