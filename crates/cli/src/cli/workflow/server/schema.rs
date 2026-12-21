//! Task-oriented tools. The same envelope describes every response.
use serde_json::{json, Value};

/// Every tool that can launch a worker ends its description with this notice, so a client
/// approving a call sees the cost and the access the worker receives.
const LAUNCH: &str = " Launches paid workers that run shell commands and edit their leased checkout, which release discards.";

/// The tools whose description carries [`LAUNCH`].
const LAUNCHING: [&str; 3] = ["operation_start", "operation_continue", "operation_recover"];

pub(super) fn tools(operations: bool) -> Value {
    let text = json!({"type":"string"});
    let list = json!({"type":"array","items":text});
    let provider = json!({"type":"string","enum":["claude","codex"]});
    let tool = |name: &str, description: &str, properties: Value, required: &[&str]| {
        let description = if LAUNCHING.contains(&name) {
            format!("{description}{LAUNCH}")
        } else {
            description.to_owned()
        };
        json!({
            "name":name, "description":description,
            "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
            "outputSchema":{"type":"object","properties":{
                "version":{"type":"integer","const":2},
                "status":{"type":"string","enum":["ok","blocked"]},
                "cursor":{"type":["string","null"]},
                "next":{"type":["string","null"]},"build":text,"text":text},
                "required":["version","status","text","cursor","next","build"]}
        })
    };
    let mut tools = json!([]);
    let filter = json!({"family":text,"operation":text,"worker":text,"kind":text,"call":text,"manual":{"type":"boolean"},"latest":{"type":"boolean"}});
    let mut search = filter.clone();
    search["text"] = text.clone();
    search["regex"] = json!({"type":"boolean"});
    tools.as_array_mut().expect("tool array").extend([
        tool(
            "journal_list",
            "List local observations in this family or one selected population.",
            filter,
            &[],
        ),
        tool(
            "journal_search",
            "Search original evidence literally or by regular expression.",
            search,
            &["text"],
        ),
        tool(
            "journal_show",
            "Read one observation and identify related evidence.",
            json!({"id":{"type":"integer","minimum":1},"latest":{"type":"boolean"}}),
            &["id"],
        ),
        tool(
            "journal_transcript","Read selected native messages. Use latest to include later evidence.",
            json!({"family":text,"from":{"type":"integer","minimum":1},"to":{"type":"integer","minimum":1},"tool":list,"conversation":{"type":"boolean","description":"Focus on owner and agent messages."},"latest":{"type":"boolean"}}),&[]
        ),
        tool(
            "journal_note",
            "Save a tentative lead with optional sources.",
            json!({"text":text,"source":list}),
            &["text"],
        ),
        tool(
            "journal_page",
            "Continue the most recent journal result from next.",
            json!({"cursor":text}),
            &["cursor"],
        ),
    ]);
    if operations {
        let number = json!({"type":"integer","minimum":1});
        let id = json!({"id":text});
        tools.as_array_mut().expect("tool array").extend([
            tool("operation_start","Preview one investigation per task. Omit instructions to use the role from the subject commit. Set launch true only for dispatch. Each launch creates a new operation. List operations after a lost response.",json!({"summary":text,"purpose":{"type":"string","enum":["search","review"]},"task":{"type":"array","minItems":1,"items":text},"instructions":text,"role":text,"worker":provider,"model":text,"subject":text,"base":text,"expect":text,"register":text,"anchor":text,"heading":text,"partitions":number,"classify":{"type":"boolean"},"prepare":{"type":"array","items":text,"description":"N=COMMAND runs Bash in task N checkout before paid dispatch. Number tasks from one."},"material":{"type":"array","items":text},"journal":{"type":"boolean","description":"Supply the journal helper throughout a search. Defaults to the launching session. Reviews always receive it. Default cutoffs are taken at launch."},"parallel":number,"launch":{"type":"boolean"}}),&["summary","purpose","task","role","worker"]),
            tool("operation_list","Find this session's recent operations, or all sessions in the project.",json!({"all":{"type":"boolean"}}),&[]),
            tool("operation_inspect","Read recent events in a confirmed native conversation. Use after for new events or all for full history.",json!({"id":text,"conversation":text,"after":text,"all":{"type":"boolean"}}),&["id","conversation"]),
            tool("operation_show","Read exchanges and worker results without launching.",id.clone(),&["id"]),
            tool("operation_wait","Wait up to ten seconds or return on intervention. Supply after to wait for a newer revision.",json!({"id":text,"seconds":{"type":"integer","minimum":0},"after":{"type":"integer","minimum":0}}),&["id"]),
            tool("operation_continue","Send one worker a follow-up at an identified position.",json!({"id":text,"conversation":text,"position":number,"message":text,"instructions":text,"replace":{"type":"boolean","description":"Explicitly reconstruct in a fresh conversation without native context."},"carry":{"type":"array","items":text},"carry_input":{"type":"array","items":text,"description":"Input names to retain from the previous exchange."},"subject":text,"base":text}),&["id","conversation","position","message"]),
            tool("operation_recover","Reconcile interrupted attempts and dispatch authorized queued work.",id.clone(),&["id"]),
            tool("operation_cancel","Request cancellation of running and queued workers.",id,&["id"]),
            tool("operation_capacity","Set the concurrency limit shared across this clone. Increasing it can unblock previously authorized workers.",json!({"workers":number}),&["workers"]),
            tool("operation_page","Continue the most recent operation result from next. Never repeat a paid call for another page.",json!({"cursor":text}),&["cursor"]),
        ]);
    }
    tools
}

#[cfg(test)]
mod tests {
    /// The claim: every route that can launch a worker names its cost and access, and no other
    /// tool does.
    #[test]
    fn launching_tools_name_cost_and_access() {
        let tools = super::tools(true);
        let tools = tools.as_array().expect("a list of tools");
        for tool in tools {
            let name = tool["name"].as_str().expect("a name");
            let description = tool["description"].as_str().expect("a description");
            let launches =
                ["operation_start", "operation_continue", "operation_recover"].contains(&name);
            assert_eq!(description.contains("paid workers"), launches, "{name}");
            assert_eq!(description.contains("shell commands"), launches, "{name}");
            assert_eq!(description.contains("release discards"), launches, "{name}");
        }
    }
}
