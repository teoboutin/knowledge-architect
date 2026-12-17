# Design

## Local workers

### Start a separate turn for every assignment `##independent-exec`

Run [Codex in non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode)
with a prompt on stdin, the read-only sandbox and JSON events. Leave
credentials with the installed client per `design@harnesses@adapter-boundary`.
Disable user configuration and automatic project instructions to avoid
inheriting the operator's assignment. The scratch directory may be outside
a repository. Keep the thread available to history queries. Native
`exec resume` carries a conversation forward and would break independence.
Work recovery instead replays the stored response.

A local probe with Codex CLI 0.177.4 read a random marker and returned
the expected object. The fixture's project instruction marker was absent
from the stored thread. Progress appeared as a separate assistant message.
Accept only the final answer in one completed turn on one identified thread.
A broken stream can still identify a session worth investigating. Keep
cache observations optional. Use the supervisor in
`design@agents@cli-supervision` for stopping and exit evidence and apply
`design@agents@worker-response` before using any reply.

**Relies on:**

- `design@harnesses@adapter-boundary`
- `design@agents@cli-supervision`
- `design@agents@worker-response`
