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

## When a report outlives the attempt

In the managed repeat at “Recover what readers could find through older record conventions”, three of six Claude investigations
timed out. The runner at `path@cli@src/cli/operation/processes.rs`
allowed 900 seconds. The native transcripts of those three already
held 179, 204 and 184 distinct tool requests respectively. Only the
first had saved its written report. Collection preserved all 45,297
bytes despite the missing final reply. The gaps also named the capture
limit for incomplete output. That message alone cannot establish
that the limit was reached.

Show the deadline to both parties and distinguish a saved supplement
from a completed exchange. Consider whether callers need to vary the
deadline. For long investigations, suggest saving sections as they
are ready and explain how to continue with a new scratch directory.

The two searches without a saved file then continued under the same
native session IDs. Both returned reports from fresh scratch directories
and exited successfully. Their tool request totals grew from 204 to
208 and from 184 to 193. A caller seeing just the continuation could
easily underestimate the investigation behind either report.
