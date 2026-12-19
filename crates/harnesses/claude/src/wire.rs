//! Read only the provider fields needed to establish one delivery.
use knowledge_architect_agents::{Event, Usage, WorkerResponse};
use serde_json::Value;

pub(super) fn decode(bytes: &[u8], id: &str) -> Result<Vec<Event>, String> {
    let mut initialized = false;
    let mut result = None;
    for line in bytes
        .split(|&b| b == b'\n')
        .filter(|l| !l.iter().all(u8::is_ascii_whitespace))
    {
        let row: Value = serde_json::from_slice(line).map_err(|_| "invalid Claude JSON stream")?;
        let kind = row["type"].as_str().ok_or("missing Claude event type")?;
        if row["session_id"] != id {
            return Err("missing or foreign Claude session id".into());
        }
        let init = kind == "system" && row["subtype"] == "init";
        if result.is_some() {
            // A late notice is a `system` row of the session other than an init. The result
            // alone carries the reply and its success, and the supervisor reads the exit apart,
            // so a notice changes nothing delivered, and refusing it discards finished work. It
            // is dropped unreported, like the metadata before the result.
            //
            // Claude Code 2.1.347 wrote a `task_summary` row here when the worker had called a
            // tool and inherited `CLAUDE_CODE_ENVIRONMENT_KIND=bridge`, as under Remote Control.
            // Accepting that subtype alone would tie the rule to a name the provider can change.
            // Removing that undocumented variable would leave the next notice refused.
            //
            // Every other type stays refused. A second result, a conversation row or an init
            // contradicts the reply, and an unknown type does not say that it is none of them.
            if kind != "system" || init {
                return Err("data after Claude result".into());
            }
            continue;
        }
        if init {
            if initialized {
                return Err("duplicate Claude init".into());
            }
            initialized = true;
        } else if !initialized {
            return Err("missing Claude init".into());
        } else if kind == "result" {
            result = Some(row);
        }
    }
    let row = result.ok_or("missing Claude result")?;
    let usage = &row["usage"];
    let mut events = vec![
        Event::Session(id.to_owned()),
        Event::Usage(Usage {
            read: usage["cache_read_input_tokens"].as_u64(),
            written: usage["cache_creation_input_tokens"].as_u64(),
        }),
    ];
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
    } else {
        let reply = row["result"]
            .as_str()
            .and_then(|s| serde_json::from_str::<WorkerResponse>(s).ok());
        events.push(match reply {
            Some(r) => Event::Reply(r),
            None => Event::Failure("invalid worker reply, inspect the session".into()),
        });
    }
    Ok(events)
}
