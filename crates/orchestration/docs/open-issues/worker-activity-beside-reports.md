---
kind: opportunity
---
# Show how a search or review ran alongside the worker's findings

A convincing summary can come from a much narrower investigation than
the caller expected. Give the main session enough information to notice
a surprising run and decide whether to inspect it or ask for follow-up.

## What prompted this

During the engineering knowledge redesign the owner questioned how
quickly four historical searches finished. The caller had limited
them to selected snapshots, short reports and read-only search tools,
and disabled native persistence. Only the replies and approximate run
times remained. Those were direct Claude invocations.

Repeating the investigation through managed operations let the caller
inspect live conversations. Counting activity across the workers still
required reading individual native transcripts. The report renderer in
`path@cli@src/cli/operation/show.rs` gives the conversation and attempt,
status, answers and artifact locations. See
`design@orchestration@independent-investigations` for what a completed
assignment establishes.

## Leads

Consider elapsed time, model used, turns, tool calls and failures per
attempt alongside reported coverage and gaps. Give the reader a route
to inspect the underlying conversation. Decide which measures each
backend can establish reliably. Distinguish an unavailable measure from
zero and a resumed exchange from the whole conversation.

For example, one Claude assistant message can occupy several transcript
rows and request multiple tools. Repeated copies of the request in
provider metadata can inflate a naive count. A shell command can read
many revisions at once. A failed search can also be evidence. Use these
observations to choose what deserves scrutiny. A minimum number of calls
would reward unnecessary work and establish little about thoroughness.
