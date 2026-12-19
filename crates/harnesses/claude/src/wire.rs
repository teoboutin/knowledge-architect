//! Decode a Claude `stream-json` run one record at a time, reading only the provider fields
//! needed to establish one delivery. Each observation is emitted by the record that
//! establishes it, so a later refusal leaves the session and any final text in place.
use knowledge_architect_agents::{Decoder, Event, Usage};
use serde_json::Value;

const FOREIGN: &str = "missing or foreign Claude session id";

/// Incremental decoder for one Claude print invocation.
pub(super) struct Stream {
    /// The session requested or continued, or else the one the init confirms.
    expected: Option<String>,
    initialized: bool,
    result: bool,
    /// Set by the first refusal or by `finish`. Later records add nothing, so a row after a
    /// contradiction, such as a foreign result, never delivers an answer.
    stopped: bool,
}

impl Stream {
    /// Every record must carry `expected` as its session. Without one, the init names the
    /// session and every later record must match it.
    pub(super) fn new(expected: Option<String>) -> Self {
        Self {
            expected,
            initialized: false,
            result: false,
            stopped: false,
        }
    }

    fn read(&mut self, line: &[u8]) -> Result<Vec<Event>, &'static str> {
        let row: Value = serde_json::from_slice(line).map_err(|_| "invalid Claude JSON stream")?;
        let kind = row["type"].as_str().ok_or("missing Claude event type")?;
        let init = kind == "system" && row["subtype"] == "init";
        let id = row["session_id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(FOREIGN)?;
        match &self.expected {
            Some(expected) if expected != id => return Err(FOREIGN),
            None if !init => return Err("missing Claude init"),
            _ => (),
        }
        if self.result {
            // A late notice is a `system` row of the session other than an init. The result
            // alone carries the reply and its success, and the supervisor reads the exit
            // apart, so a notice changes nothing delivered and refusing it would discard
            // finished work. It is dropped unreported, like the metadata before the result.
            //
            // Claude Code 2.1.347 wrote a `task_summary` row here when the worker had called a
            // tool and inherited `CLAUDE_CODE_ENVIRONMENT_KIND=bridge`, as under Remote Control.
            // Accepting that subtype alone would tie the rule to a name the provider can change.
            //
            // Every other type is refused. A second result, a conversation row or an init
            // contradicts the reply, and an unknown type does not say that it is none of them.
            if kind != "system" || init {
                return Err("data after Claude result");
            }
            return Ok(vec![]);
        }
        if init {
            if self.initialized {
                return Err("duplicate Claude init");
            }
            self.initialized = true;
            self.expected = Some(id.to_owned());
            return Ok(vec![Event::Session(id.to_owned())]);
        }
        if !self.initialized {
            return Err("missing Claude init");
        }
        // Conversation rows, rate limits and other metadata before the result deliver
        // nothing, so only their type and session are read.
        if kind != "result" {
            return Ok(vec![]);
        }
        self.result = true;
        Ok(delivery(&row))
    }
}

/// The usage, the final text exactly as written and any failure the result declares. The
/// text is kept even when the result reports an error, so the caller can still read it.
fn delivery(row: &Value) -> Vec<Event> {
    let usage = &row["usage"];
    let mut events = vec![Event::Usage(Usage {
        read: usage["cache_read_input_tokens"].as_u64(),
        written: usage["cache_creation_input_tokens"].as_u64(),
    })];
    let text = row["result"].as_str();
    if let Some(text) = text {
        events.push(Event::Reply(text.to_owned()));
    }
    if row["subtype"] != "success" || row["is_error"] != false {
        let reason = match row["subtype"].as_str() {
            Some("error_max_turns") => "turn limit reached",
            Some("error_max_budget_usd") => "budget limit reached",
            Some("error_during_execution") => "execution failed",
            _ => "unclassified error",
        };
        events.push(Event::Failure(format!(
            "Claude {reason}, inspect the session"
        )));
    } else if text.is_none() {
        events.push(Event::Failure(
            "Claude result without text, inspect the session".into(),
        ));
    }
    events
}

impl Decoder for Stream {
    fn record(&mut self, line: &[u8]) -> Vec<Event> {
        if self.stopped || line.trim_ascii().is_empty() {
            return vec![];
        }
        self.read(line).unwrap_or_else(|reason| {
            self.stopped = true;
            vec![Event::Failure(reason.into())]
        })
    }

    fn finish(&mut self) -> Vec<Event> {
        if std::mem::replace(&mut self.stopped, true) || self.result {
            return vec![];
        }
        let reason = if self.initialized {
            "missing Claude result"
        } else {
            "missing Claude init"
        };
        vec![Event::Failure(reason.into())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const INIT: &str = r#"{"type":"system","subtype":"init","session_id":"a"}"#;
    const NOTICE: &str = r#"{"type":"system","subtype":"task_summary","session_id":"a"}"#;

    fn result(session: &str, subtype: &str, is_error: bool, text: Option<&str>) -> String {
        let mut row = json!({
            "type": "result",
            "subtype": subtype,
            "session_id": session,
            "is_error": is_error,
            "usage": {"cache_read_input_tokens": 0},
        });
        if let Some(text) = text {
            row["result"] = text.into();
        }
        row.to_string()
    }

    fn decode(expected: Option<&str>, rows: &[&str]) -> Vec<Event> {
        let mut stream = Stream::new(expected.map(str::to_owned));
        let mut events: Vec<Event> = rows
            .iter()
            .flat_map(|row| stream.record(row.as_bytes()))
            .collect();
        events.extend(stream.finish());
        events
    }

    fn usage() -> Event {
        Event::Usage(Usage {
            read: Some(0),
            written: None,
        })
    }

    fn failure(event: Option<&Event>, reason: &str) -> bool {
        matches!(event, Some(Event::Failure(f)) if f.contains(reason))
    }

    /// The init reports the session before the result arrives, and plain prose is
    /// delivered verbatim with no reply parsing.
    #[test]
    fn session_on_init_and_text_verbatim() {
        let text = "Plain prose, {not JSON}.\n[klarch:question] kept as written";
        let mut stream = Stream::new(Some("a".into()));
        assert_eq!(
            stream.record(INIT.as_bytes()),
            vec![Event::Session("a".into())]
        );
        let assistant = r#"{"type":"assistant","session_id":"a","message":{}}"#;
        assert!(stream.record(assistant.as_bytes()).is_empty());
        let end = result("a", "success", false, Some(text));
        assert_eq!(
            stream.record(end.as_bytes()),
            vec![usage(), Event::Reply(text.into())]
        );
        assert!(stream.record(NOTICE.as_bytes()).is_empty());
        assert!(stream.finish().is_empty());
    }

    /// A result declaring an error still delivers its text first. A failed result
    /// without text reports the classified failure alone.
    #[test]
    fn failed_result_keeps_text() {
        let end = result("a", "success", true, Some("answer"));
        let events = decode(Some("a"), &[INIT, &end]);
        assert_eq!(
            events[..3].to_vec(),
            vec![
                Event::Session("a".into()),
                usage(),
                Event::Reply("answer".into())
            ]
        );
        assert!(failure(events.get(3), "unclassified error"));
        assert_eq!(events.len(), 4);
        let end = result("a", "error_max_turns", true, None);
        let events = decode(Some("a"), &[INIT, &end]);
        assert_eq!(
            events[..2].to_vec(),
            vec![Event::Session("a".into()), usage()]
        );
        assert!(failure(events.get(2), "turn limit reached"));
        assert_eq!(events.len(), 3);
    }

    /// A foreign session becomes one diagnostic after the observations already made.
    /// Neither its answer nor a later correlated answer is delivered.
    #[test]
    fn foreign_session_keeps_earlier_observations() {
        let foreign = result("b", "success", false, Some("foreign answer"));
        let own = result("a", "success", false, Some("own answer"));
        let events = decode(Some("a"), &[INIT, &foreign, &own]);
        assert_eq!(events[0], Event::Session("a".into()));
        assert!(failure(events.get(1), "foreign Claude session"));
        assert_eq!(events.len(), 2);
        let other_init = INIT.replace(r#""a""#, r#""b""#);
        let events = decode(Some("a"), &[&other_init, &foreign]);
        assert!(failure(events.first(), "foreign Claude session"));
        assert_eq!(events.len(), 1);
        let events = decode(Some("a"), &[INIT, &own, &foreign]);
        assert_eq!(events[2], Event::Reply("own answer".into()));
        assert!(failure(events.get(3), "foreign Claude session"));
        assert_eq!(events.len(), 4);
    }

    /// Without an expected session the init names it, and later rows must match it.
    #[test]
    fn unexpected_start_adopts_the_init_session() {
        let init = INIT.replace(r#""a""#, r#""b""#);
        let end = result("b", "success", false, Some("answer"));
        assert_eq!(
            decode(None, &[&init, &end]),
            vec![
                Event::Session("b".into()),
                usage(),
                Event::Reply("answer".into())
            ]
        );
        let other = result("c", "success", false, Some("x"));
        let events = decode(None, &[&init, &other]);
        assert!(failure(events.get(1), "foreign Claude session"));
        assert_eq!(events.len(), 2);
        assert!(failure(
            decode(None, &[&end]).first(),
            "missing Claude init"
        ));
    }

    /// A refused late row follows the delivered answer instead of replacing it.
    #[test]
    fn late_row_is_refused_after_the_answer() {
        let end = result("a", "success", false, Some("answer"));
        let assistant = r#"{"type":"assistant","session_id":"a"}"#;
        let events = decode(Some("a"), &[INIT, &end, NOTICE, assistant, NOTICE]);
        assert_eq!(events[2], Event::Reply("answer".into()));
        assert!(failure(events.get(3), "data after Claude result"));
        assert_eq!(events.len(), 4);
    }

    /// Finishing reports what never arrived, once, and nothing after a refusal.
    #[test]
    fn finish_reports_a_missing_result_once() {
        let mut stream = Stream::new(Some("a".into()));
        assert!(stream.record(b"  ").is_empty());
        stream.record(INIT.as_bytes());
        assert!(failure(stream.finish().first(), "missing Claude result"));
        assert!(stream.finish().is_empty());
        assert!(failure(
            decode(Some("a"), &[]).first(),
            "missing Claude init"
        ));
        let events = decode(Some("a"), &[INIT, "{"]);
        assert!(failure(events.get(1), "invalid Claude JSON stream"));
        assert_eq!(events.len(), 2);
    }
}
