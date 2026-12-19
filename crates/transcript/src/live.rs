//! Read a single native conversation through the same decoders as history.
//! Replay the complete prefix to restore provider state, then expose only
//! rows beyond the saved boundary. A call may precede the boundary and
//! its result follow it.
use crate::{
    reader::{claude, codex, Entry},
    Actor, Evidence,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Provider namespace for a confirmed conversation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Native {
    /// Claude Code's project transcript.
    Claude,
    /// Codex rollout file.
    Codex,
}

/// One identified local source. The file's content must confirm the id.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Source {
    /// Provider that recorded this file.
    pub native: Native,
    /// Full native session id.
    pub session: String,
    /// Location at the time of discovery.
    pub path: PathBuf,
}

/// Opaque boundary after complete native records.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Position {
    bytes: usize,
    fingerprint: String,
    finished: bool,
}

/// Whether the native writer has finished a record.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Tail {
    /// All available bytes form complete records.
    Complete,
    /// More bytes may complete this line.
    Pending(usize),
    /// The writer stopped in the middle of a record.
    Truncated(usize),
}

/// A single item in a native message.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    /// Physical record number, starting at one.
    pub line: usize,
    /// Kept item within the same record, starting at one.
    pub item: usize,
    /// Native event or message identifier, where recorded.
    pub event_id: Option<String>,
    /// Native identity shared between request and response.
    pub tool_id: Option<String>,
    /// Timestamp exactly as supplied.
    pub timestamp: Option<String>,
    /// Attribution and recorded tool data.
    pub evidence: Evidence,
    /// Readable rendering for inspection.
    pub text: String,
}

/// Observations since a known position. An empty successful read is
/// distinct from a missing transcript.
#[derive(Debug)]
pub struct Snapshot {
    /// Next boundary for this conversation.
    pub next: Position,
    /// Complete events in source order.
    pub events: Vec<Observation>,
    /// Unreadable records or other limitations on interpreting this source.
    pub gaps: Vec<String>,
    /// A partial last row stays outside the committed boundary.
    pub tail: Tail,
}

impl Source {
    /// Locate a worker by exact id without relying on its old checkout or cwd.
    ///
    /// # Errors
    /// The provider store cannot be read or the location is ambiguous.
    pub fn find(native: Native, session: &str) -> Result<Option<Self>, String> {
        if session.is_empty() || session.contains(['/', '\\']) {
            return Err("invalid session identifier".into());
        }
        let files = match native {
            Native::Claude => claude::top_level_files(&claude::transcript_dir()?)?,
            Native::Codex => {
                codex::store::files(&codex::store::home().ok_or("missing Codex home")?)?
                    .unwrap_or_default()
            }
        };
        let mut found = files.into_iter().filter(|p| {
            p.file_stem()
                .and_then(|v| v.to_str())
                .is_some_and(|stem| match native {
                    Native::Claude => stem == session,
                    Native::Codex => stem.ends_with(&format!("-{session}")),
                })
        });
        let path = found.next();
        if found.next().is_some() {
            return Err("ambiguous native transcript location".into());
        }
        Ok(path.map(|path| Self {
            native,
            session: session.into(),
            path,
        }))
    }

    fn position(&self, meta: &std::fs::Metadata, bytes: &[u8]) -> Position {
        let mut hash = Sha256::new();
        hash.update(format!("{:?}", self.native));
        hash.update(self.session.as_bytes());
        hash.update([0]);
        #[cfg(not(unix))]
        hash.update(self.path.as_os_str().as_encoded_bytes());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            hash.update(meta.dev().to_le_bytes());
            hash.update(meta.ino().to_le_bytes());
        }
        #[cfg(not(unix))]
        hash.update(format!("{:?}", meta.created().ok()));
        hash.update(bytes);
        Position {
            bytes: bytes.len(),
            finished: false,
            fingerprint: hash.finalize().iter().map(|b| format!("{b:02x}")).collect(),
        }
    }

    /// Identify the last complete record without interpreting the conversation.
    /// The reader verifies both the native id and this fingerprint on use.
    ///
    /// # Errors
    /// The source is not readable.
    pub fn mark(&self) -> Result<Position, String> {
        let (meta, bytes) = self.bytes(None)?;
        let end = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        Ok(self.position(&meta, &bytes[..end]))
    }

    fn bytes(&self, limit: Option<&Position>) -> Result<(std::fs::Metadata, Vec<u8>), String> {
        let file = std::fs::File::open(&self.path).map_err(|e| e.to_string())?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("expected a transcript file".into());
        }
        let mut bytes = Vec::new();
        file.take(limit.map_or(meta.len(), |p| p.bytes as u64).min(meta.len()))
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if let Some(pos) = limit {
            if bytes.len() != pos.bytes
                || self.position(&meta, &bytes).fingerprint != pos.fingerprint
            {
                return Err("native evidence changed before the review boundary".into());
            }
        }
        Ok((meta, bytes))
    }

    /// Read only the original records present at dispatch.
    ///
    /// # Errors
    /// Missing, changed or contradictory native source.
    pub fn through(&self, position: &Position) -> Result<Snapshot, String> {
        self.decode_range(None, position.finished, Some(position))
    }

    /// Inspect a snapshot. Set finished only when the writer has stopped.
    ///
    /// # Errors
    /// Missing, replaced, truncated or contradictory source.
    pub fn read(&self, after: Option<&Position>, finished: bool) -> Result<Snapshot, String> {
        self.decode_range(after, finished, None)
    }

    fn decode_range(
        &self,
        after: Option<&Position>,
        finished: bool,
        limit: Option<&Position>,
    ) -> Result<Snapshot, String> {
        let (meta, bytes) = self.bytes(limit)?;
        let start = after.map_or(0, |p| p.bytes);
        if let Some(position) = after {
            if start > bytes.len()
                || self.position(&meta, &bytes[..start]).fingerprint != position.fingerprint
                || (start > 0
                    && bytes.len() > start
                    && bytes[start - 1] != b'\n'
                    && bytes[start] != b'\n')
            {
                return Err(
                    "transcript changed before the saved position. Inspect from the beginning"
                        .into(),
                );
            }
        }
        let mut end = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        let mut tail = Tail::Complete;
        if end < bytes.len() {
            let line = bytes[..end].iter().filter(|b| **b == b'\n').count() + 1;
            if finished {
                if parse(&bytes[end..]).is_none() {
                    tail = Tail::Truncated(line)
                }
                end = bytes.len();
            } else {
                tail = Tail::Pending(line)
            }
        }
        if end < start {
            return Err("saved position extends into an unfinished row".into());
        }
        let skip = bytes[..start].split_inclusive(|b| *b == b'\n').count();
        let mut snapshot = Snapshot {
            next: self.position(&meta, &bytes[..end]),
            tail,
            events: vec![],
            gaps: vec![],
        };
        snapshot.next.finished = finished;
        if end == 0 {
            return Ok(snapshot);
        }
        let rows = bytes[..end]
            .split_inclusive(|b| *b == b'\n')
            .enumerate()
            .map(|(i, row)| {
                let value = parse(row);
                if value.is_none()
                    && i >= skip
                    && !row.trim_ascii().is_empty()
                    && tail != Tail::Truncated(i + 1)
                {
                    snapshot.gaps.push(format!("malformed record L{}", i + 1));
                }
                value
            });
        let (entries, inventory) = self.decode(rows, skip)?;
        for (category, what, line) in inventory.unknown_lines {
            if category == "Codex" && what == codex::PENDING_CALL {
                if (!finished && limit.is_none())
                    || (line <= skip && after.is_some_and(|p| p.finished))
                {
                    continue;
                }
            } else if line <= skip {
                continue;
            }
            snapshot.gaps.push(format!("{category}: {what} at L{line}"));
        }
        let mut previous = 0;
        let mut item = 0;
        for entry in entries.into_iter().filter(|e| e.line > skip) {
            item = if entry.line == previous { item + 1 } else { 1 };
            previous = entry.line;
            snapshot.events.push(Observation {
                line: entry.line,
                item,
                event_id: entry.event_id,
                tool_id: entry.tool_use_id,
                timestamp: (!entry.timestamp.is_empty()).then_some(entry.timestamp),
                evidence: entry.evidence,
                text: entry.text,
            });
        }
        Ok(snapshot)
    }

    fn decode(
        &self,
        rows: impl Iterator<Item = Option<serde_json::Value>>,
        skip: usize,
    ) -> Result<(Vec<Entry>, crate::inventory::Inventory), String> {
        let dir = self.path.parent().unwrap_or(Path::new("."));
        match self.native {
            Native::Codex => {
                let thread = codex::decode(&self.path, dir, |_| true, rows.map(Ok))?
                    .ok_or("missing Codex thread")?;
                if thread.session.session_id != self.session {
                    return Err("foreign Codex thread".into());
                }
                Ok((thread.session.entries, thread.inventory))
            }
            Native::Claude => {
                let file = claude::File {
                    path: self.path.clone(),
                    lines: rows
                        .map(|v| v.map_or(claude::Raw::Malformed, claude::Raw::Json))
                        .collect(),
                };
                let echoes = claude::earlier_echoes(&file, skip);
                let corpus = claude::Corpus::of_files(dir, vec![file]);
                let mut sessions = corpus
                    .sessions
                    .into_iter()
                    .filter(|s| s.session_id == self.session);
                let session = sessions.next().ok_or("no matching Claude session")?;
                if sessions.next().is_some() {
                    return Err("ambiguous Claude session runs".into());
                }
                let entries = session
                    .entries
                    .into_iter()
                    .filter(|e| !echoes.contains(&e.line))
                    .collect();
                Ok((entries, corpus.inventory))
            }
        }
    }
}

fn parse(bytes: &[u8]) -> Option<serde_json::Value> {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()
        .filter(serde_json::Value::is_object)
}

impl Snapshot {
    /// A confirmed worker's user channel can carry automated assignments.
    /// No message on that channel alone establishes owner authority.
    pub fn as_worker(&mut self) {
        for e in &mut self.events {
            if e.evidence.actor == Actor::Owner {
                e.evidence.actor = Actor::Unknown;
            }
        }
    }
}

#[cfg(test)]
mod tests;
