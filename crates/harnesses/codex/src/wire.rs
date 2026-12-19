//! Decode one independent Codex turn record by record. Report a confirmed
//! thread, commentary and the final answer as they arrive and keep them after
//! a later failure. The answer text is passed on unparsed.
use knowledge_architect_agents::{Decoder, Event, Usage};
use serde_json::Value;

const INVALID: &str = "invalid Codex execution stream";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// No thread confirmed yet.
    Thread,
    /// Thread confirmed, turn not started.
    Turn,
    /// Inside the turn, before the final answer.
    Items,
    /// The final answer was reported. Only the end of the turn may follow.
    Answered,
    /// The turn completed. Nothing may follow.
    Complete,
    /// A diagnostic was reported or decoding finished. Later records are ignored.
    Stopped,
}

pub(super) struct Stream {
    /// The thread a continuation must stay on, then the confirmed thread.
    expected: Option<String>,
    phase: Phase,
}

impl Stream {
    pub(super) fn new(expected: Option<String>) -> Self {
        Self {
            expected,
            phase: Phase::Thread,
        }
    }

    fn step(&mut self, row: &Value, events: &mut Vec<Event>) -> Result<(), &'static str> {
        let kind = row["type"].as_str().ok_or(INVALID)?;
        match kind {
            "thread.started" => {
                let id = row["thread_id"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or(INVALID)?;
                // Checked before the phase so that a second thread names the contradiction.
                if self.expected.as_deref().is_some_and(|e| e != id) {
                    return Err("foreign Codex thread");
                }
                if self.phase != Phase::Thread {
                    return Err("repeated Codex thread start");
                }
                self.expected = Some(id.to_owned());
                events.push(Event::Session(id.to_owned()));
                self.phase = Phase::Turn;
            }
            _ if self.phase == Phase::Complete => return Err("data after the Codex turn"),
            "turn.started" if self.phase == Phase::Turn => self.phase = Phase::Items,
            "item.started" | "item.updated" if self.phase == Phase::Items => (),
            "item.completed" if self.phase == Phase::Items => self.item(&row["item"], events)?,
            "turn.completed" if matches!(self.phase, Phase::Items | Phase::Answered) => {
                let usage = &row["usage"];
                events.push(Event::Usage(Usage {
                    read: usage["cached_input_tokens"].as_u64(),
                    written: usage["cache_write_input_tokens"].as_u64(),
                }));
                if self.phase == Phase::Items {
                    return Err("Codex turn completed without a final answer");
                }
                self.phase = Phase::Complete;
            }
            // The provider message is not forwarded. The thread stays open to inspection.
            "turn.failed" if matches!(self.phase, Phase::Items | Phase::Answered) => {
                return Err("Codex turn failed, inspect the thread");
            }
            _ => return Err(INVALID),
        }
        Ok(())
    }

    fn item(&mut self, item: &Value, events: &mut Vec<Event>) -> Result<(), &'static str> {
        match item["type"].as_str().ok_or(INVALID)? {
            "agent_message" => match item["phase"].as_str() {
                // Progress is kept apart and never stands in for the answer.
                Some("commentary") => {
                    if let Some(text) = item["text"].as_str() {
                        events.push(Event::Commentary(text.to_owned()));
                    }
                }
                Some("final_answer") => {
                    let text = item["text"].as_str().ok_or(INVALID)?;
                    events.push(Event::Reply(text.to_owned()));
                    self.phase = Phase::Answered;
                }
                _ => return Err(INVALID),
            },
            "error" => return Err("Codex item failed, inspect the thread"),
            // Tool calls, reasoning and file changes are metadata, kept in the thread.
            _ => (),
        }
        Ok(())
    }
}

impl Decoder for Stream {
    fn record(&mut self, line: &[u8]) -> Vec<Event> {
        let mut events = Vec::new();
        if self.phase == Phase::Stopped || line.trim_ascii().is_empty() {
            return events;
        }
        let outcome = serde_json::from_slice::<Value>(line)
            .map_err(|_| INVALID)
            .and_then(|row| self.step(&row, &mut events));
        if let Err(reason) = outcome {
            self.phase = Phase::Stopped;
            events.push(Event::Failure(reason.to_owned()));
        }
        events
    }

    fn finish(&mut self) -> Vec<Event> {
        match std::mem::replace(&mut self.phase, Phase::Stopped) {
            Phase::Complete | Phase::Stopped => Vec::new(),
            _ => vec![Event::Failure("incomplete Codex execution stream".into())],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THREAD: &str = r#"{"type":"thread.started","thread_id":"a"}"#;
    const OTHER: &str = r#"{"type":"thread.started","thread_id":"b"}"#;
    const TURN: &str = r#"{"type":"turn.started"}"#;
    const NOTE: &str = r#"{"type":"item.completed","item":{"type":"agent_message","phase":"commentary","text":"looking"}}"#;
    const ANSWER: &str = r#"{"type":"item.completed","item":{"type":"agent_message","phase":"final_answer","text":"Plain prose, {not JSON"}}"#;
    const DONE: &str = r#"{"type":"turn.completed","usage":{"cached_input_tokens":9}}"#;
    const FAILED: &str = r#"{"type":"turn.failed","message":"secret"}"#;

    fn run(expected: Option<&str>, lines: &[&str]) -> Vec<Event> {
        let mut stream = Stream::new(expected.map(str::to_owned));
        let mut events: Vec<Event> = lines
            .iter()
            .flat_map(|l| stream.record(l.as_bytes()))
            .collect();
        events.extend(stream.finish());
        events
    }

    fn reply() -> Event {
        Event::Reply("Plain prose, {not JSON".into())
    }

    fn usage() -> Event {
        Event::Usage(Usage {
            read: Some(9),
            written: None,
        })
    }

    /// Catches holding the answer until the turn ends, parsing it, or merging commentary.
    #[test]
    fn answer_arrives_as_text() {
        let mut stream = Stream::new(None);
        assert_eq!(
            stream.record(THREAD.as_bytes()),
            [Event::Session("a".into())]
        );
        assert!(stream.record(TURN.as_bytes()).is_empty());
        assert_eq!(
            stream.record(NOTE.as_bytes()),
            [Event::Commentary("looking".into())]
        );
        assert_eq!(stream.record(ANSWER.as_bytes()), [reply()]);
        assert_eq!(stream.record(DONE.as_bytes()), [usage()]);
        assert!(stream.finish().is_empty());
        assert!(stream.finish().is_empty());
    }

    /// Catches dropping a delivered answer when the turn then fails or stops short.
    #[test]
    fn answer_survives_failure() {
        for tail in [&[FAILED][..], &[], &[ANSWER, DONE], &[DONE, DONE]] {
            let lines = [&[THREAD, TURN, ANSWER][..], tail].concat();
            let events = run(None, &lines);
            assert_eq!(events[..2], [Event::Session("a".into()), reply()]);
            assert_eq!(events.iter().filter(|e| **e == reply()).count(), 1);
            assert!(matches!(events.last(), Some(Event::Failure(s)) if !s.contains("secret")));
        }
    }

    /// Catches reporting a foreign thread as the session or passing on its answer.
    #[test]
    fn foreign_thread() {
        let events = run(Some("a"), &[OTHER, TURN, ANSWER, DONE]);
        assert!(matches!(&events[..], [Event::Failure(_)]));
        let events = run(None, &[THREAD, TURN, NOTE, OTHER, ANSWER, DONE]);
        assert!(matches!(
            &events[..],
            [Event::Session(a), Event::Commentary(_), Event::Failure(s)]
                if a == "a" && s.contains("foreign")
        ));
        let events = run(Some("a"), &[THREAD, TURN, ANSWER, DONE]);
        assert_eq!(events, [Event::Session("a".into()), reply(), usage()]);
    }

    /// Catches treating tool and reasoning items as protocol errors or as replies.
    #[test]
    fn metadata_is_ignored() {
        let tool = r#"{"type":"item.started","item":{"type":"command_execution"}}"#;
        let done = r#"{"type":"item.completed","item":{"type":"command_execution","exit_code":0}}"#;
        let events = run(None, &[THREAD, TURN, tool, done, "", ANSWER, DONE]);
        assert_eq!(events, [Event::Session("a".into()), reply(), usage()]);
    }
}
