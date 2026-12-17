//! Decode one independent turn, retaining a known thread even after failure.
use knowledge_architect_agents::{Event, Usage};
use serde_json::Value;

pub(super) fn decode(bytes: &[u8]) -> Result<Vec<Event>, String> {
    let mut events = Vec::new();
    if let Err(reason) = turn(bytes, &mut events) {
        if events.is_empty() {
            return Err(reason.to_owned());
        }
        events.push(Event::Failure(reason.to_owned()));
    }
    Ok(events)
}

fn turn(bytes: &[u8], events: &mut Vec<Event>) -> Result<(), &'static str> {
    let invalid = "invalid or incomplete Codex execution stream";
    let mut started = false;
    let mut reply = None;
    let mut complete = false;
    for line in bytes
        .split(|&b| b == b'\n')
        .filter(|l| !l.trim_ascii().is_empty())
    {
        if complete {
            return Err(invalid);
        }
        let row: Value = serde_json::from_slice(line).map_err(|_| invalid)?;
        match row["type"].as_str().ok_or(invalid)? {
            "thread.started" if events.is_empty() => {
                let id = row["thread_id"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or(invalid)?;
                events.push(Event::Session(id.to_owned()));
            }
            "turn.started" if !events.is_empty() && !started => started = true,
            "item.started" | "item.updated" if started && reply.is_none() => (),
            "item.completed" if started && reply.is_none() => {
                let item = &row["item"];
                match item["type"].as_str().ok_or(invalid)? {
                    "agent_message" => match item["phase"].as_str() {
                        Some("commentary") => (),
                        Some("final_answer") => {
                            reply = Some(
                                serde_json::from_str(item["text"].as_str().ok_or(invalid)?)
                                    .map_err(|_| "invalid Codex worker reply")?,
                            );
                        }
                        _ => return Err(invalid),
                    },
                    "error" => return Err(invalid),
                    _ => (),
                }
            }
            "turn.completed" if started => {
                let usage = &row["usage"];
                events.push(Event::Usage(Usage {
                    read: usage["cached_input_tokens"].as_u64(),
                    written: usage["cache_write_input_tokens"].as_u64(),
                }));
                events.push(Event::Reply(reply.take().ok_or(invalid)?));
                complete = true;
            }
            _ => return Err(invalid),
        }
    }
    complete.then_some(()).ok_or(invalid)
}
