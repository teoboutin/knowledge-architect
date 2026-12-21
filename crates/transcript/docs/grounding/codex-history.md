# Codex history evidence

## Which sessions and actions a history query can recover `subject:codex-history-discovery`

### One installation with Codex CLI 0.177.4 `tag:applicability`

Measured on 2026-12-17 with Codex CLI 0.177.4. The local inventory
also contains children written by 0.178.0. These are observations of
one installation and one long conversation. The API can change.

### Read-only comparison

The [app-server protocol](https://learn.chatgpt.com/docs/app-server)
documents stored history access without resuming a session. Generate
the installed protocol with `codex app-server generate-json-schema --out <scratch>`.
Inspect the v2 thread list, read, turns list and items list request and
response definitions. Start `codex app-server --listen stdio://` and
initialize with experimental API access. Send no resume or turn request.

| Probe | Observation |
| --- | --- |
| Page thread/list with defaults | One interactive thread |
| Repeat with every ThreadSourceKind and an empty modelProviders array | Two threads, no children of the active thread |
| Repeat for archived threads and for two explicit child ids | Neither query returned the children |
| Read those children individually by id with thread/read | Both named the expected parent |
| Read the active thread's metadata | Working directory, Git evidence and path present |
| Page thread/turns/list ascending with itemsView full, five turns per page | 43 distinct turns, including eight compactions |
| Page thread/items/list ascending with limit 250 | 2,136 distinct non-reasoning item ids in the same order as the turn pages in a paired measurement |

The thread was active. Compare counts within one capture. In the first
comparison all 222 assistant messages matched in order and all 53 projected
user messages matched local text exactly. Four additional local messages
with the user role were environment context. In the paired item comparison
the projection included 215 child activities naming 76 child ids. It
had 1,540 command executions and no item id matching any of the 1,626
completed local exec call pairs. Projected effects alone cannot reconstruct
the request and its returned value. Five paired spawn requests also had
no corresponding item id. This comparison checks identity and text, never
the quality of an agent's work.

### Local cross-check

Run `cargo x transcript-kinds --codex --json`. Count the first session
metadata record per file separately from repeated headers. Of 78 files,
76 were children. Seventeen children carried the parent's metadata in
line two. Before the first task start in those files all 1,968 records
with a call id matched an id in the parent. Counting those actions again
would misattribute them to a child. In the child files the inventory
found 70 user-role messages and no completed UserMessage items.
A separate exec session had a completed UserMessage. Even completion
does not establish human authorship in a programmatic session.

Keep probe output private. Compare identifiers and message text in
memory and retain only aggregate results. Do not copy a session into a
fixture. Recheck the protocol when the inventory changes or a review
finds missing evidence.
