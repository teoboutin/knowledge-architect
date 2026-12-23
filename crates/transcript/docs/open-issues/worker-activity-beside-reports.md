---
kind: opportunity
---
# Show how much an agent did beside what it reported

A convincing summary can come from a much narrower investigation than the
caller expected. The owner once questioned how quickly four historical
searches had finished. The caller had limited their tools and sources, and
only the replies and rough run times remained.

`transcript show --subagents --tools` gives the raw material today. Counting
from it by hand is slow and easy to get wrong.

## Leads

Consider elapsed time, model, turns, tool calls and failures for each agent,
beside its report. Keep an unavailable measure distinct from zero and give a
route to the conversation.

What misleads a naive count

- One message of Claude Code can occupy several rows and request several tools.
- Metadata can repeat a request.
- One shell command can read many revisions, and a failed search can be
  evidence.
- A continued exchange shows only its own requests. Two investigations that
  delivered after 4 and 9 more requests had made about 200 before.

Use the measures to choose what deserves a look. A minimum number of calls
would reward pointless work.
