# Design

How transcript is built, and why.

## The transcripts `group:the-transcripts`

### One command, `transcript`, reads the agent harness's session transcripts over a project, so every binary offers it `##transcript-command-reads-any-project`

`klarch transcript` reads the transcripts the agent harness writes on disk, for the transcript
reviewer, the assembly of a plan document and any survey of past sessions. It is a variant of
`cli`'s command enum, so every binary that flattens it offers the command, per
`design@cli@the-commands-are-a-library-module`. Its function takes the project's root, and shares its readers
with the nonprinting review operation, per `design@knowledge-architect@transcript-crate`.

Keep harness-specific discovery, chain construction and attribution
behind the reader. Each session supplies ordered entries with source
coordinates. List, show and search select from those entries. Match raw
text before display, keeping tool inclusion independent of abbreviation.
The reviewer needs to find overlooked work, check claims about the
owner's words and identify actions the owner should know about. That
requires distinguishing a request from a result and preserving evidence
of omissions across providers. A planning excerpt may leave out tools.
See review guidance.

It serves `goal@usable-development-methods`, since without it a session that
consults a transcript writes its own script. `design@knowledge-architect@shared-product-scope` has
knowledge-architect provide the tool, so that each session of a target project gets the same
result, since, on the owner's word, the owner took the transcript commands' tasks in. The task is
one workflow guidance asks of every project that adopts the workflow, with no procedure of this
repository's own, so it is a published crate's to automate, not the maintenance tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`. The nearest rival, a command of the maintenance tool, is
never published, so a project that adopts the workflow, such as thaum, would have no copy.

**Relies on:**

- `design@cli@the-commands-are-a-library-module`
- `design@xtask@a-local-task-is-the-maintenance-tool-s`

### `transcript` runs in a project whatever its `[agents] harness` declares, an empty list included `##transcript-runs-whatever-the-declared-harness`

`klarch transcript` runs inside a project, after the version refusal of
`design@check@installed-binary-version-check`, whatever the project's `[agents] harness`, per
`design@check@agents-table`: the transcripts are the harness's own, whether or not the project
installs the workflow. A project can change execution settings or uninstall a harness
without losing the need to review prior decisions. Search the available
Claude Code and Codex stores together, even with no configured harness.
A failed store leaves a visible gap when another can answer. A missing
store contributes no evidence. An existing empty store can answer an
empty query. Refuse when neither source can be read.

### Read local Codex events for action evidence and child discovery `##codex-history-source`

The comparison in `path@transcript@docs/grounding/codex-history.md` found the
app-server projection useful for checking the conversation. Even with
all source kinds selected the listing missed children, and the item
projection did not preserve the request ids of the outer tool calls.
Use stored events as the source for the Codex adapter. Use the API
as a control during investigation. Combining both streams would count
some events twice. Reconsider the direct reader when the interface
recovers these relationships and outcomes.

Keep file identity from the opening metadata. In a child history the
next line can be the parent's metadata followed by inherited events.
Do not attribute that prefix to the child. Keep unknown records and
partial writes visible as gaps. Exclude private reasoning and never
emit raw metadata or parse diagnostics containing user content.

An interactive CLI or editor thread's completed UserMessage supplies
owner text. Its user-role messages alone also carry environment context.
Use completed AgentMessage items for agent text. A noninteractive
prompt remains unattributed. Keep messages between agents as dispatch
or peer evidence and never read encrypted content. Attach children by
parent id, keeping the immediate parent when displaying a nested report.
Ignore a child's inherited prefix before its own first task start.
Report unresolved parentage and mismatched thread ids.

Preserve Codex physical lines, completed item ids and call ids. Keep
the local request and result separate. An execution inside a tool can
have an exit code independent of the outer response. Preserve these
outcomes separately. A repeated ordinal or completed id cannot add
a second owner instruction. Missing ordinals and unmatched calls
raise warnings. The local reader never requests another API page.

### Inspect a native conversation while it grows `##live-source`

A provider's recorded role, an attributed actor and a query label
answer different questions. A user channel can hold a dispatch,
an interruption notice or a tool result. Keep the original role and
structured tool values alongside the readable projection. Treat a
worker's interactive channel alone as insufficient evidence that an
owner spoke. Report the conversation and latest requested exchange
separately. A native file can span several exchanges.

Inspect only an exact native identity. Report an unavailable source or
ambiguous run separately from a successful read with no new events.
Replay the captured prefix through the history decoders to restore
call matching, inherited context and deduplication. Replaying a single
conversation costs a read of that file but requires no persisted decoder
state. Emit items only beyond the previous physical boundary. Bind a
position to the source, file identity and digest of the consumed prefix.
A rewritten file can reuse a byte offset for unrelated evidence.

Leave an unfinished row pending while the writer runs. Report a malformed
complete line as a gap. A final unterminated record can still contain
valid JSON, so inspect its contents when the writer has finished.

### Resolve and display from one captured file `##session-snapshot`

Resolve handles over the project, then compute the selected file's
inventory from the bytes used in resolution. Preserve the handle from
the project and select the session by its file-local ordinal. Read child
files only when requested. A file can contain several roots with the
same session id under `design@transcript@transcript-session-split`.
Reopening the file can select another root or leave no session at the
chosen position. A test replaced two sessions with one between resolution
and display and caught the second read. This does not assume a provider
normally rewrites its files.

**Relies on:**

- `design@transcript@transcript-session-split`

### The lists a session reads from a project's transcripts, for the workflow's procedures and for a survey of past sessions, are verbs of `transcript`, computed from the transcripts `##transcript-query-verbs`

Three verbs are built. `list` prints one row per session of the project, oldest first, with its handle, its first and last
time, its git branches, its count of lines the owner typed, of compactions and of subagents, and its
first message from the owner; `--branch`, `--containing` and `--since` filter, `--branch` as
`design@transcript@branch-sessions-by-git-branch-or-worktree` says. `show` prints one
session's kept lines in file order, each with its line number and its label, from `--from` a text
the owner typed or from `--from-line` a line number it prints, which excludes `--from`, to `--to` a
text the owner typed after the first line printed or to `--to-line` a line number, which excludes
`--to`, with `--subagents`, `--tools`, `--full`, and `--redact`, per
`design@transcript@show-bounds-by-the-owner-s-typed-text` and
`design@transcript@show-redacts-private-data`. `search` prints each kept line whose text matches a regular
expression, with `--role`, `--tool` and `--tools`; the role `tool` keeps the tool lines, as `--tools`
does. Each prints a header first, a refusal of `show` included, per
`design@transcript@transcript-format-tolerated-and-reported`, and `--json` prints one object per row
or line instead. The output is internal, per
`design@knowledge-architect@printed-output-internal-unless-named`, which makes no machine-readable
form stable, so the JSON of `--json` is internal too; so are the forms workflow guidance reads,
each session's handle that `list` prints, each line's number that `search` prints, and `show`'s
lines in order with their labels and each line's number, its header and its last line under
`--redact`. The exit codes are
`design@cli@exit-code-ladder`'s: 1 when a verb finds nothing to print, or `show`'s argument names
no session or more than one, or `--from`, `--from-line`, `--to` or `--to-line` reaches no line; 2 when the transcript
directory, a file, a regular expression or a date cannot be read, or `--redact` refuses: no home
directory, on Windows no `APPDATA`, or a `redact.toml` it cannot read or refuses, per
`design@transcript@redaction-refuses-before-printing`.

The review before a merge needs the
sessions of a branch, and `list --containing` computes the session holding the message where a
piece of work begins. The
nearest rival, one verb that prints a whole extraction, leaves those two lists and every survey to a
script each session writes again, which `design@knowledge-architect@shared-product-scope` gives to a
tool knowledge-architect provides once its owner has taken the task in: on the owner's word, the
owner took the transcript commands' tasks in. The inventory of the transcripts' line kinds, the measurement taken before a value of the
format is classed, is no list for a survey of past sessions: it serves the reader's maintainers
alone, so it is `cargo x transcript-kinds`, per `design@xtask@a-local-task-is-the-maintenance-tool-s`,
and not a verb.

**Relies on:**

- `design@xtask@a-local-task-is-the-maintenance-tool-s`

### Select branch candidates from recorded branches and feature paths `##branch-sessions-by-git-branch-or-worktree`

Use the recorded Git branch and working directories in Codex history.
Report absent branch evidence on a filtered query. In Claude Code,
`list --branch` and `search --branch` take the `gitBranch` field a chain
line carries, or a `cwd` inside the branch's feature worktree, whose path the caller computes
through worktree-pool and hands in, per `design@worktree-pool@feature-worktree-verb`, since this
crate depends on git alone, per `design@knowledge-architect@transcript-crate`: a session that
moved there by `cd`, per session guidance, can carry on its lines a
`gitBranch` that does not name the branch, `HEAD` until the branch's first push, measured, per
the historical Claude worktree investigation.

The caller supplies both the current path under the principal checkout and the older
path under the common Git directory. A session can outlive its worktree and the switch
of layouts. Both paths remain evidence after removal. A branch label with no possible
feature path can still match `gitBranch`. Failure to discover the paths is an error
because falling back to that field alone can silently lose a session.

The match gives candidates for review. The branch names `feat/x` and `feat+x` can
both produce the directory `feat+x`. A later registration alone cannot identify
which branch an old session used, as recorded in
`issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch`.

**Relies on:**

- `design@knowledge-architect@transcript-crate`

### `show` starts and ends at a text the owner typed, or at a line number where the line is none the owner typed `##show-bounds-by-the-owner-s-typed-text`

`show --from-line` starts where a piece of work begins at a
line the owner did not type, such as the agent's after a merge, at the number `search` prints: a
`--from` that matched any line's text would start at an earlier line quoting the same words.
`show --to` ends where a design discussion ends, at the owner's word on its last checkpoint, for the
committed transcript of planning guidance, after the first line the owner
typed that holds its words, as `--from` starts; it searches after the first line printed, so the
same words given to both end at their next occurrence and not at the start. `--to-line` ends at a
line the owner did not type, as `--from-line` starts at one.

### A Claude transcript file is cut into sessions where the `sessionId` changes and where a root that is no compaction opens `##transcript-session-split`

A session opens at the first chain line of a top-level `.jsonl` file, at a chain line whose
`sessionId` differs from the previous one's, and at a chain line whose `parentUuid` is null or absent that
is no `compact_boundary` line. A compaction and a resumed process stay in their session.

The rule turns on how the harness writes, measured over every transcript of the machine it was
designed on, Claude Code 2.1.306 to 2.1.310, on 2026-10-25: a compaction writes a boundary with a
null parent and keeps its file and its `sessionId`, in 7 of 7; a resumed session appends to its file
under its `sessionId`, its first new line with a parent, in 3 of 3; `/clear` starts a new file under
a new `sessionId`, while the process keeps the earlier id in its paths, in the owner's test of it.
Re-take it with `klarch transcript list --all-projects --json`, whose rows name each session's
`file` and count its `compactions`, and with
`jq -r 'select(.sessionId) | .sessionId' <file> | sort -u` over a file. The nearest rival, one
session per file, agrees with every file measured; the rule is kept because the format is
internal, per `design@transcript@transcript-format-tolerated-and-reported`, and a file holding two
sessions would read as one with nothing reporting it.

A fork can copy an earlier conversation and then continue under a
different id. A reviewer looking up the opening message missed work in
the continuation. Link both handles in the listing when a version one
`derived-from` names a Claude session via `fork` and the continuation's
first chain line points to the last copied uuid in that file. In both
observed forks an earlier root also had the continuation's id. Ids alone
would link the wrong run. Preserve the split and match each run's own
words. Never treat a clear or compaction as evidence of a fork.

### A Claude subagent file belongs to the session that dispatched it, found by its `sessionId` and the call its `meta.json` names `##subagent-file-attached-to-its-dispatcher`

A subagent file, under the parent file's directory `subagents/`, is attached to the session of its
parent file whose `sessionId` its lines carry, and where that id holds several sessions, to the one
holding the `tool_use` its `meta.json` names as `toolUseId`, searched through the top-level file and
the other subagent files, and otherwise to the last of them, or to the file's last session; a
subagent file whose top-level file holds no session is still read and counted. Measured over every
subagent file of the owner's machine on 2026-11-12, 2573 files, with the script in the message of
"[review] Repairs of the fourth round: the subagent attachment takes a head of its own, and the
rivals and measurements the heads omitted": the lines of each carry the `sessionId` its parent file
is named by, the `meta.json` of 2058 names a `toolUseId` and of 515 none, and the `sessionId` of
each holds one session of its parent file, so no file measured needs the call or the fallbacks. The
rule keeps the call because the cut of `design@transcript@transcript-session-split` can give one
`sessionId` several sessions, and the call `meta.json` names is then the one record of which
session dispatched the file; its rival, the last of those sessions, would read the file as
dispatched by a session that did not dispatch it, with nothing reporting it. The rival of the whole
rule, the subagent files read apart from every session, leaves `show --subagents` unable to
print a session's subagents after its lines, and the transcript reviewer to read what a session
dispatched.

**Relies on:**

- `design@transcript@transcript-session-split`

### Preserve unambiguous Claude handles and qualify provider collisions `##one-handle-per-session`

Use the full Codex thread id with a `codex:` prefix. A duplicate id across
active and archived files gives no basis to choose one. Exclude both and
report the ambiguity. If a Claude handle matches a Codex prefix, qualify
that handle with `claude:` before filtering. The unqualified prefix must
leave the caller a choice.

A Claude session's handle is its `sessionId`'s first 8 characters, with `#2` and on for a later session
whose handle those characters already give, of the same id or of another sharing them, and a number
already given, as by a `sessionId` that holds `#`, is passed over. The count runs over every file
the run reads, so every handle `list` prints names one session, which `show` resolves, and the
the transcript reviewer needs stable session names from `list`. The nearest rival, numbering per `sessionId`,
gives two ids sharing their first 8 characters one handle; a refusal of that handle naming both ids
leaves a session no argument reaches where one of the ids holds a second session, since its id then
names two sessions, and a refusal naming a form that resolves needs an argument form of its own for
what a handle already is.

### Every kept line of a transcript is labelled by its fields, and a line no field places by a whole text or a leading tag the harness writes, never by a substring of its text `##transcript-labels-in-code`

Each kept line takes the label of the first row of the mapping it meets, over `type`, `isMeta`,
`isCompactSummary`, `origin.kind`, `interruptedMessageId`, `toolUseResult`, `attachment.type`,
`attachment.origin.kind`, a queued command's `attachment.commandMode` where it carries no origin, the `system` subtypes, and whether the line sits in a subagent file. The
owner's words are the lines labelled `owner`, `owner-queued`, `owner-answer` (an answer to a
question tool) and `owner-command` (a command such as `/clear`, read from its `local_command`
line's `commandRun`, or, where the harness writes none, from the leading `<command-name>` tag of its
line); `owner-interrupt` is the owner's interrupt of a turn and `owner-shell` a
command the owner ran with the `!` prefix, acts of the owner and no words; `injected` carries the
kind of what the harness or another agent delivered, a model's refusal of a turn, a shell command's
or a command's output and a fork's inherited context included; `agent` is the session's text; `dispatch` is a
field-less `user` line of a subagent file that no row above it places, the text its dispatcher or
its workflow wrote; `tool` is a tool call or its result; a line no row places is `unlabelled`,
printed and counted, in a file none of whose `user` lines carries a field as in any other.

A tool request is evidence of an attempt. Only the result supplies an
outcome, and only where the provider recorded one. Preserve the tool
identifier and direction separately for each item, even on a shared line.
A result alone cannot establish where an agent was dispatched. Use calls
when connecting children to their dispatchers.

A field-less `user` line, one that carries none of `isMeta`, `isCompactSummary` and `origin`, is
read by its text in five rows, each before the `dispatch` row: its whole text equal to one of the
interrupt texts the harness writes is `owner-interrupt`, where `interruptedMessageId` is absent; and,
in a top-level file, a text that opens with the harness's `<bash-input>` tag is `owner-shell`, and one
that opens with `<bash-stdout>`, on the child of such a line, is `injected shell-output`; a text
that opens with `<command-name>` is `owner-command`, and one that opens with
`<local-command-stdout>`, on the child of such a line, is `injected command-output`, so a
message that opens with a pasted output tag, and that no field places, stays unlabelled. A
`<command-name>` line that a line carrying `commandRun` names as its parent is that command's
echo, printed once by the `commandRun` line. A forked subagent's file opens with a
`fork-context-ref` line, outside the chain, which is shown as `injected fork-context` with the line of
the parent's file, found by its `parentLastUuid`, up to which the fork inherits its context; the
copy of the parent's dispatching call and of its result that the fork's file holds next is not
shown, since the parent's file shows the call, and shown again it would read as one the fork made.

The rule is learned from a failure: a filter on text substrings once dropped one of the owner's
messages from a review, and an owner's message that opens with a pasted tag reads as injected text
to any tag test. So no text row reads a line its fields place: an owner's typed message carries
`origin.kind` `human`, and keeps its label whatever its text; and a row reads a whole text or a
leading tag the harness writes, never a substring. The lines they read are those no field places, which
would otherwise be unlabelled or read as `dispatch`, so a text row moves no line out of an owner's
label, and in a subagent file a shell tag or a command tag places nothing, since no owner types
there. What is excluded, labelling a line the owner typed by a phrase in its text, reaches a test
that reads what a line means in the discussion, and not a tag the harness writes around the owner's
command. The texts the field rows read are the prefix that names a skill's body, inside a line
its fields already mark injected, and the leading `<command-name>` and `<local-command-stdout>` tags
of a `local_command` line that carries no `commandRun`, in a top-level file, which its subtype
already places as a command: each chooses a kind or a command, never a side. The header reads the marker of a cut text, inside a line
its fields already label injected or tool, per `design@transcript@cut-text-reported`: it chooses no
label. The command holds the rule, per
planning guidance, with a test over a fixture of each
row.

The text rows exist because no field places those lines. A reader of fields alone would read the
owner's interrupt in a subagent file as its dispatcher's text, and every run over such a session
would ask for an unlabelled line to be reported that no release of the reader can place. Naming the
shapes in the transcript reviewer's text instead would leave each session to apply a text rule by
its own reading, which planning guidance refuses. Measured over every transcript of the owner's
machine, Claude Code 2.1.306 to 2.1.316, on 2026-11-07: an interrupt with no
`interruptedMessageId`, at top level or in a subagent file, a `<bash-input>` line, and a subagent
file's dispatcher lines carry the same key beyond those of every chain line, `promptId`, and every
other interrupt carries the id. Measured on 2026-11-11 over the same transcripts: at Claude Code
2.1.321, `/compact` writes a field-less `user` line opening with `<command-name>` and its
`<local-command-stdout>` child, and `/restart` writes the same two as `local_command` lines, none
of them carrying `commandRun` nor named by a line that does; every other `<command-name>` line is an
echo a `commandRun` line names. The `local_command` half is re-taken with the script in the message
of "[transcript] A command the harness writes with no `commandRun` is the owner's, named by its
leading `<command-name>` tag", and the `user` half with the rows `top user owner-command (no field)`
and `top user injected command-output (no field)` of `cargo x transcript-kinds`. The keys of the `user` lines, one row per place and label they take, the
lines that carry no field the mapping reads in rows of their own, are re-taken with
`cargo x transcript-kinds`, whose rows count each key over the lines of their row.
A top-level prompt with no other attribution fields and both `turnOrigin` and
`promptSource` equal to `sdk` is `unattributed`. The channel identifies neither
a person nor a script. Check it before interrupt and command text. A partial SDK
marker remains unlabelled. Two sessions spent findings on known headless prompts.
Counting those as unknown format made the warning fire even when every line was
understood. The inventory placed all 31 such lines across versions 2.1.337 and
2.1.347 with both fields. Keep warning about unknown shapes.

### The transcript reader tolerates every line it does not know, and every run reports each one `##transcript-format-tolerated-and-reported`

The reader knows, and marks as used or ignored on purpose, the top-level types, the `system`
subtypes, the `attachment.type` values, the content item types and the `origin.kind` values the
harness writes, as measured. A value outside them is counted, never a failure:
every verb's header names each with its count and its first file and line, with the count of
`unlabelled` lines, each line that is no JSON and each file a run over one project leaves out
because its first chain line holds no `cwd`, and ends, where any of them is non-zero, with the line asking for it to be reported as a finding
on the checker in the retrospective. It serves `goal@the-workflow-improves-through-real-use`
by that route, per retrospective guidance.

The harness documents the format as internal: "The entry format is internal to Claude Code and
changes between versions, so scripts that parse these files directly can break on any release", at
https://code.claude.com/docs/en/sessions. Over the window measured, each version added types or
keys and none removed or renamed one the labels use; each line type, with the versions that wrote
it and its keys, is listed by `cargo x transcript-kinds`, over every project's files the reader
reads, the subagent files included, where a metadata line, which carries no `version`, shows
`versions none`, and the header of `klarch transcript list --all-projects` names any value outside
the sets, and a value is classed on that measurement, per
`design@transcript@format-classed-on-the-inventory`. A strict reader,
refusing a line type or a value it does not know, would fail on each release that adds a type: over
the transcripts of the machine the reader was designed on, Claude Code 2.1.306 to 2.1.310, each
version added a line type, an attachment type or a key with the feature it shipped. A third-party
parser, claude-code-log, printed a warning on every line of the new types, its issue 116 reporting
that "Claude Code 2.1.x emits a few new top-level JSONL types" it did not recognise. A silent
tolerant one hides a renamed field, against `design@model@a-failed-parse-is-loud`.

**Relies on:**

- `design@model@a-failed-parse-is-loud`

### A value of the transcripts' format is classed on the inventory the reader's own files take, never on a pipeline written for the occasion `##format-classed-on-the-inventory`

Before a value outside the known sets is classed, its line kind is measured with
`cargo x transcript-kinds`: per place and kind, its count, its harness versions and each key with
its count, over every project's files the reader reads, labelled by the reader's own rows. The
nearest rival, a `find` and `jq` pipeline written for the occasion, is code no test runs: a `find`
with global depth options reads 42 of the 963 files the reader reads, the subagent files missed, as
the message of "[core] The line-type command of the transcript format head reads the subagent files
too" measured on the owner's machine on 2026-10-31. The inventory is the maintenance tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

### Report omissions in the selected sessions and leave the saved files unopened `##cut-text-reported`

Every verb names cuts by file and line for the sessions selected by handle,
branch, date and owner text. Include their children when read. Keep these
notices when the query hides tools, bounds a display or matches only a few
lines. A notice in an unrelated session led reviewers to investigate the
wrong file. Attach each notice to its source event. Keep reader failures
across the files surveyed since a failure can prevent selection itself.
A cut alone raises no request to report a reader gap.

Claude writes `... (truncated <N> chars)` on a new line, sometimes with
`, full result in <path>` inside the parentheses. Report the count and
any pointer at the end of an agent or workflow result or task notification.
Usage and diagnostics may follow the closing result tag. A command that displayed test fixtures once caused the header to name
their fictitious paths. Mark ambiguous matches as possible cuts without
promoting quoted paths to evidence. Ignore command inputs and the output
tags of owner shell commands. These rules never choose the message label,
per `design@transcript@transcript-labels-in-code`.

A Claude tool result beginning with `<persisted-output>`, a size, a
“Full output saved to” path in that session's tool-results directory
and a “Preview (first 2KB)” heading carries only a preview. Report
the original size and pointer even if the closing tag is missing. In
a scan of top-level files on the development machine all 118 such
results had these fields (116 Bash, two Grep). Report incomplete
opening evidence as uncertain. Never parse a second marker inside
a preview. Apply the same redaction to pointers as to message text,
including `design@transcript@paths-outside-the-project`.

It serves the transcript reviewer, which reads a cut report as whole where nothing says it is cut,
against `design@transcript@transcript-format-tolerated-and-reported`, which has every run report
what it holds less of. The nearest rival, `show` printing the file the path names, reads outside the
transcript directory `design@transcript@transcript-directory-resolution` resolves, in the harness's
temporary task directory, where the file may be gone when the reviewer reads; told of the cut and
the path, the reviewer reads the file where it exists.

**Relies on:**

- `design@transcript@transcript-format-tolerated-and-reported`

### A project's transcripts are the files whose first line ran in the project's root or under it `##transcript-directory-resolution`

Include the principal checkout and verified live linked worktrees.
A registration alone can survive a removed checkout and name a directory
another project now occupies. Reject traversal in recorded directories.
For Codex, check the opening metadata's working directory before decoding
the body. Walk rollout files in sessions and archived_sessions under
CODEX_HOME or the home directory's .codex. The common query checks
descendants because a session can start inside a crate.

The Claude Code transcript directory is `$CLAUDE_CONFIG_DIR/projects/`, or `~/.claude/projects/` where the
variable is unset. A top-level file belongs to the project when the `cwd` of its first chain line is
the project's root or a path under it, both canonicalised where they exist, so a session started in
a worktree under the root is the project's; from a linked worktree, the same path in the
repository's main checkout counts too, since a reviewer reads from a worktree of its own the
sessions that ran in the main checkout; `--all-projects` reads every file. The harness names
each project's directory by a rule of its own, "your working directory path with non-alphanumeric
characters replaced by `-`", truncated at 200 characters with an undocumented hash and overridden by
`CLAUDE_CODE_PROJECT_DIR_NAME`, on the same page of its documentation: the nearest rival, recomputing
that name from the root, reproduces an internal rule and misses a worktree's sessions, which sit in
another directory.

### Confirm each review range before extracting it `##review-evidence`

Review begins with an explicit list of contributing sessions, including any
relevant continuations. Capture both providers once under
`design@transcript@session-snapshot`. Use the complete listed handle from
`design@transcript@one-handle-per-session`. The command's prefix lookup
can identify a different session after the original disappears. Confirm
opening words against an owner-typed message. A quoted or automated prompt
cannot supply the anchor.

An explicit start names a kept line and requires the opening to match
the latest typed owner message at or before it. Otherwise require a
unique opening in the range. Require an exact final line when supplied.
A new message can repeat the opening after extraction, so limit the
search for the marker to the pinned end. Each request can fail on its own.
Never treat an unavailable session as an empty successful extraction.

Preserve labels, source lines and full available text. Signal cuts,
reader limitations and unmatched tool events. Keep file and discovery
notices distinct from the rows used to compare a pinned range, since
later writes can change the notices. In particular the call reading a
live Codex session has no result yet. Pair calls within the selected
range and omit the duplicate whole-file pending count from review.
A missing result within the range stays missing even after an appended
reply. Keep other reader warnings visible. Separate tool events from the
serialized messages for review guidance.
A result can contain credentials. Apply configured redaction to text and
keep the actions in scratch even after redaction. Matching a call with a
result supplies evidence for judgement, never proof of disclosure.

**Relies on:**

- `design@transcript@session-snapshot`
- `design@transcript@one-handle-per-session`

## The redaction `group:the-redaction`

### `--redact` is an option of `show` alone, which replaces the machine's private data in every string `show` prints `##show-redacts-private-data`

`show --redact` replaces, in each header line, the line naming the session's file, each kept line,
each subagent's line and lines, and the `no-session` and `no-line` messages, the project's roots,
the paths outside the project under the opt-in of `design@transcript@paths-outside-the-project`, the
home directory, other users' homes, the user name, the e-mail addresses, the owner's terms and the
hostname, each by a placeholder of its own. The rows apply in that order, each over the text the
earlier rows left, so no row rewrites a placeholder an earlier row wrote, and each replacement is
counted under the row that made it, per `design@transcript@redaction-counted-last`. The roots
precede the home rows, per `design@transcript@home-paths-from-tilde`, and the e-mail addresses, the
terms and the hostname apply last, per `design@transcript@email-then-terms-then-hostname`. Apply the same replacements to errors returned by the transcript
command. The caller can capture both streams together. Load the rules
before discovery. When the rules themselves cannot be loaded, give only
the setting or file name and the reason. A TOML diagnostic can quote
the private term and a failed read can expose the configuration path.
Refuse a dangling configuration link because treating a missing target
as absent configuration would drop the intended protections. Without `--redact`, `show` prints what it prints with no redaction and reads no file of
the redaction.

One set of replacements makes exported material easier to screen consistently.
Among the transcript commands, only `show` offers redaction. Readers use
`list` and `search` for local discovery. Revisit that choice before
publishing either output, which can contain home paths, hostnames and
addresses. Journal exports apply redaction when preparing selected
material for history.

### The e-mail addresses, then the owner's terms, then the hostname are the last rows the redaction applies `##email-then-terms-then-hostname`

The hostname is a short word, and its row is a whole-word match, per
`design@transcript@user-and-host-names`, so it can occur inside an address's domain or inside a
term: applied before them, it cuts either before its own row can match it. The addresses precede
the terms, so an address that holds a term is written `<email>` whole, every address replaced, per
`design@transcript@email-addresses-replaced`.

The nearest rival, the hostname before the addresses and the terms, fails on the built binary, as
the adversarial review of the redaction reproduced it, reported in the message of the commit "The
redaction replaces the e-mail addresses, then the owner's terms, then the hostname, and counts them
in that order": the address `jane.doe@<hostname>.example.com` printed
`jane.doe@<host>.example.com`, counted `host 1, email 0`, the local part, a person's name, printed;
the term `<hostname>-backup` printed `<host>-backup`, counted `terms 0`. The test
`an_address_then_a_term_then_the_hostname` of `path@transcript@src/redact/tests.rs` holds both
cases, and fails where the hostname's row moves before either.

**Relies on:**

- `design@transcript@user-and-host-names`
- `design@transcript@email-addresses-replaced`

### The redaction applies at each print site of `show`, never in the writer `##redaction-at-the-print-sites`

`show` hands each string it prints to the redaction at the site that prints it: each header line,
the line naming the session's file, each kept line, the subagents' lines and the refusal messages.
The rival, the redaction inside
`path@transcript@src/output.rs`, would make that module more than a copy of the writer, against
`design@knowledge-architect@a-copy-of-the-writer-per-crate`. Since each print site must apply it, a
site added later can miss it: a test over the whole output of `show --redact --subagents`, in text
and in `--json`, checks that each print site applies it.

**Relies on:**

- `design@knowledge-architect@a-copy-of-the-writer-per-crate`

### `--from` and `--to` match a line's text before the redaction `##from-and-to-match-the-raw-text`

Under `--redact`, `--from` and `--to` find their line by its text as the transcript holds it, not as
`show` prints it: a session chooses their words from the transcript it read, often in a run
without `--redact`. The rival, matching the redacted text, would miss a start or an end whose words
hold a path, a name or a term the redaction replaces.

### Under `--redact`, `show` ends its output with a line counting each row's replacements, after every entry, never in the header `##redaction-counted-last`

Under `--redact`, the last line `show` prints is
`# redacted: project <n>, outside the project <n>, home <n>, other homes <n>, user <n>, email <n>, terms <n>, host <n>`,
the rows in the order they apply, per `design@transcript@show-redacts-private-data` and
`design@transcript@email-then-terms-then-hostname`, and under `--json` the last object is
`{"redacted": {...}}`, one key per row. It follows every entry, the subagents' included, and a
`no-session` or `no-line` message, and it is printed whenever `--redact` prints anything, its counts
zero or not, so a reader sees that the option ran. Planning guidance keeps it in the committed
file. It lets a reader notice a replacement that should not have happened, such as a hostname that
is a common word rewriting the owner's words, per `design@transcript@user-and-host-names`.

The nearest rival, a header line, cannot count: `show` prints each entry as it goes, after the
header, and the header ends with the request to report what it does not recognise, per
`design@transcript@transcript-format-tolerated-and-reported` and
retrospective guidance, which a line after it would displace.

### A path under the home directory is written from `~`, under a project root from `<project>`, under another user's home from `<home>` `##home-paths-from-tilde`

Write each project root as `<project>`. Include the supplied root, the
principal checkout and verified live linked worktrees even under
`--all-projects`. A stale registration alone could mask an unrelated path.
Git may report a resolved checkout while the client records a temporary
directory alias. The macOS linked-checkout trial printed the private
path below /var/folders even with redaction on. Include spellings under
an absolute TMPDIR, the system temporary directory on Windows and the
Unix /var and /tmp aliases when their resolved
directories contain a known root. Reverse only those known mappings.
Trying to resolve arbitrary paths from the transcript would let recorded
text direct filesystem probes. Other aliases may still require explicit
terms.

The home directory, `HOME`, or `USERPROFILE` on Windows where `HOME` is
unset or empty, is written `~`. A path that opens `/home/<x>/`, `/Users/<x>/` or `C:\Users\<x>\`
and that neither replaced is written `<home>` with its separator. The roots apply first, so a root
under the home directory is written `<project>` and not `~`. Each root and the home directory is
matched as written and canonicalised, symbolic links resolved, with no verbatim prefix `\\?\` on
Windows, which the transcript never writes, per
`issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`; and each in its plain form
and in its encoded form.

A match is bounded on both sides. Before it, the character must not continue a path segment, as an
ASCII letter, an ASCII digit, `-`, `_` and `.` do, so a match opens a path, at the start of the
text or after a separator, whitespace, a quote, a bracket, `=` or `:`, as in `PATH=/home/bob/bin`
or `file:///home/bob/x`, and never ends a longer one, as `/mnt/backup/home/alice` or the `--root` of
an option would for a home `/home/alice` or an encoded home `-root`. This bound holds for the
roots, the home directory and another user's home, plain and encoded. After it, a plain prefix
needs a separator, the end of the text, or a character that cannot continue a path segment, so a
home `/home/alice` leaves `/home/alicex/x`; an encoded prefix needs the end of the text or no ASCII
letter or digit, the encoded home then written `~` with the `-` after it kept.

The private part of a path under a home directory is where it sits, which names the user; the
rest names the file, which the transcript reviewer and a later reader need. The nearest rival,
`<path removed>` in place of the path, drops which file was meant. Another user's home names that
user as the home directory names this one, so it is replaced whole: the rival `~<x>/` keeps the
name `<x>`.

The encoded form is the name the harness gives a project's directory under `projects`, each
character that is not an ASCII letter or digit written `-`, as the harness documents it in the rule
`design@transcript@transcript-directory-resolution` quotes, and as the directory names of the
owner's machine show, listed by `ls "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/projects"`. The encoding
writes `/` and `-` alike, so an encoded root's subdirectory `<root>/old` and its sibling
`<root>-old` are one string, each written `<project>-old`. The documentation names two exceptions.
A name the harness truncates at 200 characters is matched by the encoded root in no part, and its
start may or may not still match the encoded home, since the documentation does not say which
characters the truncation keeps. A name `CLAUDE_CODE_PROJECT_DIR_NAME` overrides is matched by
neither encoded row. Such a name can print as the harness wrote it, and the session's read catches
it; the plain rows still apply to every path the transcript writes in full.

### A path outside the project is written `<outside the project>`, under an opt-in of the user's file `##paths-outside-the-project`

Under `paths-outside-project = true` in the file of `design@transcript@user-level-redaction-file`,
every path that the plain roots' row left, read as the transcript writes it, before the encoded
roots and the home rows, is written `<outside the project>`: the plain roots' row has written each
path under a root `<project>`, which opens no path, so every path left is outside the project, the
home directory's, another user's home and a system path included. A path into the transcript
directory, as `~/.claude/projects/<encoded root>/...` before the home row, is one of them, and is written `<outside the project>`
whole, since the encoded roots apply after it. A path opens at a `/`, a `~/` or a drive
`<letter>:\` at the start of a token or after a quote, a backtick or an opening bracket, and ends
at whitespace, a quote, a backtick or a bracket; it is one only where it holds at least two path
components, `~` counting as one and a drive as none, so a slash command the owner types, such as
`/clear`, and a lone `/` print unchanged, since the owner's words are kept verbatim. A path holding
a space is cut at the space, and its tail is printed: where a path ends inside free text is a
guess, and the session's read catches the tail, per execution guidance.
The path that a header's cut notice names is written so too, per
`design@transcript@cut-text-reported`.

The owner reported that whether a user wants the paths outside the project replaced depends on the
user's setup. The session observed that transcripts name the directories of other projects, and
assumed that such a directory, an employer's project for example, can be what a contributor must not
publish. One rule switched on is simpler to predict than a list of private places. The rule on by
default loses: it removes the paths most setups keep useful, which the workflow names, such as the
session's scratch directory and the directory of the retrospective files. Each is counted in one
session by `klarch transcript show <session> --full > <out>`, then
`grep -o '<directory>' <out> | wc -l`, `<directory>` the directory's absolute path; a reader takes it again over any session of theirs
that used either directory. It was taken over one session of this repository, the one whose first
message of the owner opens "Is there any issue related to the transcript command", where both counts
are above zero. An opt-in under the home directory alone loses: a path under `/opt/<employer>/` or
`/mnt/work/` can be as private, and a rule half on is harder to predict.

### The user name is replaced only as a path segment, the hostname as a whole word `##user-and-host-names`

The local user name, `USER`, `USERNAME` on Windows, or else the last component of the home
directory, is written `<user>` only where it is a whole path segment: after a separator, `/` or
`\`, and before a separator, the end of the text or a character that cannot continue a path
segment, so `/tmp/<user>/` and a final segment such as `/tmp/<user>` hold it, and a word of prose,
with no separator before it, never does. The hostname, as the system reports it, is written
`<host>` as a whole word, case-sensitive, bounded by the start or the end of the text or by any
character that is not an ASCII letter or digit, `_` and `.` included, so a file name such as
`compile_..._<host>.log` holds it; its full name and its first label, the part before its first
`.`, are each replaced, the full name first, since a transcript can hold either, as a shell prompt
prints the first label.

A user name is often a common word, and the owner's words stay verbatim, so replaced everywhere it
would rewrite them; it names a person, and the owner reported that a user or a contributor of a
project that adopts the workflow may write under a pseudonym. A hostname is a whole word its owner
chose, which carries less of that risk, and some: a host named `laptop` rewrites "my laptop", which
the counts line of `design@transcript@redaction-counted-last` shows.

### Every e-mail address is written `<email>`, except in a token that holds a second `@` `##email-addresses-replaced`

A string shaped `<local>@<domain>.<tld>`, its local part and its domain written with the letters
and digits of any script, so `renée@example.fr` is replaced whole, is written `<email>`, unless the
run of characters with no whitespace that holds it holds a second `@`: the checker's references,
such as `path@model@src/entity.rs`, are shaped like an address and hold two, and transcripts are
full of them. A reference with one `@` holds no `.` after it, as in `register@goal`,
so it never matches. Every address is replaced, the public ones included: telling a public address
from a private one is a knowledge the tool does not have, and replacing one costs nothing.

### The owner's terms and the opt-in live in a user-level file, `redact.toml`, read under `--redact` alone `##user-level-redaction-file`

The file is `$XDG_CONFIG_HOME/knowledge-architect/redact.toml`, where `XDG_CONFIG_HOME` is set to an
absolute path, else `~/.config/knowledge-architect/redact.toml`, on Linux and macOS; and
`%APPDATA%\knowledge-architect\redact.toml` on Windows. The location reads the XDG Base Directory
specification, as `path@transcript@docs/grounding/xdg-base-directory.md` quotes it: where
`XDG_CONFIG_HOME` is unset or empty, `$HOME/.config` stands in its place, and a relative value is
invalid and ignored, which also keeps a project's tree, the working directory, from supplying the
file. It is read only under `--redact`, before anything is printed, and a missing file is no terms
and no opt-in. Its keys, both optional, are `terms`, a list of strings, each written `<redacted>`
as `design@transcript@term-matched-literally` and
`design@transcript@terms-matched-whatever-their-case` say; and `paths-outside-project`, the
opt-in of `design@transcript@paths-outside-the-project`. What it refuses is
`design@transcript@redaction-refuses-before-printing`. The key is `paths-outside-project`, shorter
than the slug of the head on the opt-in, since a backticked key equal to a defined id is a finding
of the check, per `design@check@backticked-bare-id`.

The terms are facts only the owner holds, set once and applied by every session that does not know
them. The rivals: a repeated `--redact-term` argument needs terms the session building the command
does not know; an environment variable holds a list in one string, which needs a separator and
quoting rules; a project-level file kept out of git does not reach a new worktree, so a session
working in one would read no terms and its `--redact` would print them. A term that matters to one
project costs only an over-redaction in the others. Where the file sits is part of the redaction while it is
the product's only user-level file, per `design@knowledge-architect@transcript-crate`.

**Relies on:**

- `design@check@backticked-bare-id`

### A term of `redact.toml` matches as the literal text the owner wrote, never as a pattern `##term-matched-literally`

Each term is written `<redacted>` wherever its text occurs, each of its characters read as itself,
a character a regular expression gives a meaning to included, such as `.`, `+` or `(`. A term is a
name the owner wants kept out, written as the owner would see it printed, and `redact.toml` gives no
key to say that a term is a pattern. The nearest rival, a term read as a regular expression,
matches what the owner did not write: the term `a.b` rewrites `axb`, and the term `C++` rewrites the
`C` of `C++` alone and prints its `++`. The test `a_term_folds_case_and_leaves_the_placeholders` of
`path@transcript@src/redact/tests.rs` holds both terms, and with the escape of each term dropped in
`Redaction::new`, it prints `<redacted>++ and <redacted> and <redacted>` for `C++ and axb and A.B`,
where the literal match prints `<redacted> and axb and <redacted>`; the mutation and its command are
in the message of the commit "[transcript, cli, agent-skills] The order of the redaction's last rows and the literal match of a term
are heads of their own, and the refusal head argues where a refusal ends and a skip begins".

### A term of `redact.toml` matches whatever its case, by Unicode case folding `##terms-matched-whatever-their-case`

Each term is written `<redacted>` wherever it occurs in any case, the case of a letter outside ASCII
folded too, so `RENÉE` matches the term `renée`. A term is a name the owner wants kept out, and
prose writes a name in more than one case, at the start of a sentence or in a heading. The nearest
rival, a match of the case as the owner wrote it, leaves the other spellings printed; folding ASCII
alone leaves them for a name with a letter outside ASCII.

### Under `--redact`, a home directory or the location of `redact.toml` unset or empty, and a `redact.toml` that cannot be read or holds a value no version reads, are each a refusal with exit 2, before anything is printed `##redaction-refuses-before-printing`

`show --redact` refuses with exit 2, naming the problem, where the home directory is unset or empty,
`HOME` and on Windows `USERPROFILE` too; where, on Windows, `APPDATA` is unset or empty, so the file
cannot be found; and where the file, present, cannot be read, is no valid TOML, holds a value of the wrong
type, or holds a term empty or of whitespace alone, which would match at every position or every
space. Each refusal is made before anything is printed, so it follows no output on stdout. The
nearest rival, going on without the row the missing value serves: a run without the home directory
prints the home paths it was asked to replace, and finds its transcripts through
`CLAUDE_CONFIG_DIR` all the same; a run without the file prints the owner's terms.

A file that is no TOML, a value of the wrong type and a term empty or of whitespace alone are read
by no version of the binary, so each is an error of the owner's file. The nearest rival for them, a
value skipped and named in the header as an unknown key is, prints the transcript without the term
or the opt-in the owner meant, and the owner learns it only by reading the header: the refusal has
the file fixed before a transcript is printed. A key the binary does not know is skipped and named
instead, per `design@transcript@unknown-redaction-key-skipped-and-named`: a newer version reads it,
so it is no error of the file, and a refusal there would stop every project pinned to an older
version, which that head argues against under its reading of
`design@knowledge-architect@adopter-upgrades`.

### A key of `redact.toml` that the binary does not know is skipped and named in the header `##unknown-redaction-key-skipped-and-named`

A key of the file outside the keys this version reads is skipped, and `show --redact` prints a header
line naming it and saying this version of the binary ignores it, before the request to report what
the header does not recognise, which stays the header's last line; the run goes on. One user-level
file is read by the pinned binaries of every project on the machine, per
setup guidance, and each target project moves to a new
version when it chooses, per `design@knowledge-architect@adopter-upgrades`. The rival, a refusal with
exit 2, makes a key the owner writes for a newer binary stop `--redact`, and planning guidance's
extraction with it, in every project pinned to an older one until that project moves its pin or the
owner removes the key: warning preserves independent upgrade timing while telling the
reader which key the older binary could not apply. A
key skipped in silence loses too: the reader of the output would not know which redaction was not
applied, which the header line tells.

### The commit SHAs a transcript quotes are left as they are `##branch-shas-kept-in-transcripts`

`--redact` replaces no commit SHA, the branch's own included. A committed transcript is a quotation
the checker never parses, so a SHA in it is no citation, per
planning guidance; telling a branch's SHA from any other hexadecimal string needs the repository and the range, which
`show` does not take; and a SHA identifies nothing private, in a file that is no long-lived source
of knowledge.

### No pattern replaces tokens or credentials: the session's read keeps that part `##secrets-left-to-the-reading`

`--redact` replaces no token and no credential: the session's whole read of the transcript before
its commit removes them, per execution guidance. The nearest rival, a
short list of token shapes, reads as a coverage it does not give, so a session would trust it in
place of the read.
