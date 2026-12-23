# The transcripts

## One command, `transcript`, reads the agent harness's session transcripts over a project, so every binary offers it `subject:transcript-command-reads-any-project`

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

The owner chose to make transcript consultation available to adopting
projects. Keeping it in our maintenance tool would leave each project
to reconstruct how to read provider formats and recognise missing
information. See `design@xtask@a-local-task-is-the-maintenance-tool-s`.

We once kept a journal of our own commands and workers beside the
transcripts. After five days it held 4,734 entries, almost all copies of what
the transcripts had, and not one note. Reviewers still lacked the id of a tool
call and every agent launched directly. Start from what a reviewer has to
find out, and add to this reader before opening a second store.

- `relies-on` `design@cli@the-commands-are-a-library-module`
- `relies-on` `design@xtask@a-local-task-is-the-maintenance-tool-s`

## `transcript` runs in a project whatever its `[agents] harness` declares, an empty list included `subject:transcript-runs-whatever-the-declared-harness`

`klarch transcript` runs inside a project, after the version refusal of
`design@check@installed-binary-version-check`, whatever the project's `[agents] harness`, per
`design@check@agents-table`: the transcripts are the harness's own, whether or not the project
installs the workflow. A project can change execution settings or uninstall a harness
without losing the need to review prior decisions. Search the available
Claude Code and Codex stores together, even with no configured harness.
A failed store leaves a visible gap when another can answer. A missing
store contributes no evidence. An existing empty store can answer an
empty query. Refuse when neither source can be read.

## Read local Codex events for action evidence and child discovery `subject:codex-history-source`

In a comparison with stored events, the app-server projection helped
check the conversation. Even with
all source kinds selected the listing missed children, and the item
projection did not preserve the request ids of the outer tool calls.
Use stored events as the source for the Codex adapter. Use the API
as a control during investigation. Combining both streams would count
some events twice. Reconsider the direct reader when the interface
recovers these relationships and outcomes.

- `relies-on` `grounding@transcript@codex-history-discovery`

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

## Inspect a native conversation while it grows `subject:live-source`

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

## Resolve and display from one captured file `subject:session-snapshot`

Resolve handles over the project, then compute the selected file's
inventory from the bytes used in resolution. Preserve the handle from
the project and select the session by its file-local ordinal. Read child
files only when requested. A file can contain several roots with the
same session id under `design@transcript@transcript-session-split`.
Reopening the file can select another root or leave no session at the
chosen position. A test replaced two sessions with one between resolution
and display and caught the second read. This does not assume a provider
normally rewrites its files.

- `relies-on` `design@transcript@transcript-session-split`

## The lists a session reads from a project's transcripts, for the workflow's procedures and for a survey of past sessions, are verbs of `transcript`, computed from the transcripts `subject:transcript-query-verbs`

Three verbs are built. `list` prints one row per session of the project, the most recently active first, with its handle, its first and last
time, its git branches, its count of lines the owner typed, of compactions and of subagents, and its
first message from the owner; `--branch`, `--containing`, `--since` and `--before` filter, `--branch` as
`design@transcript@branch-sessions-by-git-branch-or-worktree` says. `show` prints one
session's kept lines in file order, each with its line number and its label, from `--from` a text
the owner typed or from `--from-line` a line number it prints, which excludes `--from`, to `--to` a
text the owner typed after the first line printed or to `--to-line` a line number, which excludes
`--to`, with `--subagents`, `--tools`, `--conversation`, per `design@transcript@conversation-view`, `--full`, and `--redact`, per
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
script each session writes again. The inventory of the transcripts' line kinds, the measurement taken before a value of the
format is classed, is no list for a survey of past sessions: it serves the reader's maintainers
alone, so it is `cargo x transcript-kinds`, per `design@xtask@a-local-task-is-the-maintenance-tool-s`,
and not a verb.

- `relies-on` `design@xtask@a-local-task-is-the-maintenance-tool-s`

### How many sessions should a list show?

Someone usually looks for a recent session. This project had 521 when the
owner asked for a limit and the most recent first. `list` prints 20 and says
how many the filters kept, so nobody takes a shortened list for a whole
one. `--limit all --agent-runs` serves a review that needs every session of a
branch. The
order follows the last line, since a session opened days ago can be the one
in use.

Leave out sessions without a message from the owner, and count them. The
sessions worth reviewing or keeping in history are those where the owner
took part, and the owner asked to give them the most visibility. Reviewers
launched from a shell had filled nearly the whole list.

An answer in a dialog, a command or an interrupt shows that the owner took
part, even in a session where they typed nothing else. A line of unknown
author, `unlabelled` or `injected unknown`, keeps its session too. A new
format could make the owner's messages unknown to the reader, and their
sessions would then disappear. A prompt sent through the SDK or
`codex exec` is left out, although a person can have written it. The filter
reads what the harness recorded and cannot prove who was there.

## Select branch candidates from recorded branches and feature paths `subject:branch-sessions-by-git-branch-or-worktree`

Use the recorded Git branch and working directories in Codex history.
Report absent branch evidence on a filtered query. In Claude Code,
`list --branch` and `search --branch` take the `gitBranch` field a chain
line carries, or a `cwd` inside the branch's feature worktree, whose path the caller computes
through worktree-pool and hands in, per `design@worktree-pool@feature-worktree-verb`, since this
crate depends on git alone, per `design@knowledge-architect@transcript-crate`.

In a Claude Code transcript examined after a move by `cd`, the recorded
branch was `HEAD` until the first push even though `cwd` already named
the feature worktree. This explains why a branch-only search can miss
older sessions. The observation establishes no general rule about when
the field changes.

- `relies-on` `grounding@harnesses@claude-worktree-transcript`

The caller supplies both the current path under the principal checkout and the older
path under the common Git directory. A session can outlive its worktree and the switch
of layouts. Both paths remain evidence after removal. A branch label with no possible
feature path can still match `gitBranch`. Failure to discover the paths is an error
because falling back to that field alone can silently lose a session.

The match gives candidates for review. The branch names `feat/x` and `feat+x` can
both produce the directory `feat+x`. A later registration alone cannot identify
which branch an old session used, as recorded in
`issue@transcript@list-branch-lists-a-session-that-did-no-work-on-the-branch`.

- `relies-on` `design@knowledge-architect@transcript-crate`

## `show` starts and ends at a text the owner typed, or at a line number where the line is none the owner typed `subject:show-bounds-by-the-owner-s-typed-text`

`show --from-line` starts where a piece of work begins at a
line the owner did not type, such as the agent's after a merge, at the number `search` prints: a
`--from` that matched any line's text would start at an earlier line quoting the same words.
`show --to` ends where a design discussion ends, at the owner's word on its last checkpoint, for the
committed transcript of planning guidance, after the first line the owner
typed that holds its words, as `--from` starts; it searches after the first line printed, so the
same words given to both end at their next occurrence and not at the start. `--to-line` ends at a
line the owner did not type, as `--from-line` starts at one.

## `show --conversation` reads the exchange without what was inserted around it `subject:conversation-view`

Someone checking what the owner agreed to, or storing a discussion in
history, wants the exchange between owner and agent. Reports from
subagents, task notifications and compaction summaries surround it. In
one session that used many reviewers they made up nearly three quarters
of what `show` printed.

`--conversation` leaves those texts out and prints how many it left out
of each kind, so a reader knows when to look at the rest. It counts the
tool lines too. A plan put to the owner for approval, or a refusal in which
they say what to do instead, is stored as a tool call or its result. See
`issue@transcript@owner-words-in-a-refused-tool-call`.

### Why not choose the speakers one by one?

`search --role` takes roles by name, and `show` could do the same. The
owner's words arrive under several roles. An answer given in a question
dialog is `owner-answer` and a message typed while the agent works is
`owner-queued`. Someone listing `owner` and `agent` would lose both, and
nothing in the output would say so.

### Which doubtful lines stay?

A line the reader cannot place may be the owner's, so `unlabelled`,
`unattributed` and `injected unknown` stay. So does the mark of a
compaction, because the agent may have lost part of the exchange there.
Codex records that a turn was aborted without saying by whom. That stays
too, or the agent's last words would read as something it went on to do.
In a subagent's file the assignment stays, since it opens that
conversation.

### Why leave out text stored as thinking?

Claude Code 2.1.354 stores some short progress messages in blocks of type
`thinking`, which the reader drops. In one session of 23 December 2026,
31 of 167 such blocks held text. Asked whether they see these messages,
the owner answered that they see some progress messages but not all, and
thinks that `show` is right as it is (Q1477). Nobody has compared a screen
with its file. Look again if someone remembers a message that `show` lacks.

### How it combines with the other options

`--tools` still adds the tool calls. The bounds of `--from-line` and
`--to-line` apply first, so a line number from `search` works with or
without the option.

## A Claude transcript file is cut into sessions where the `sessionId` changes and where a root that is no compaction opens `subject:transcript-session-split`

A session opens at the first chain line of a top-level `.jsonl` file, at a chain line whose
`sessionId` differs from the previous one's, and at a chain line whose `parentUuid` is null or absent that
is no `compact_boundary` line. A compaction and a resumed process stay in their session.

The rule turns on how the harness writes, measured over every transcript of the machine it was
designed on, Claude Code 2.1.306 to 2.1.310, on 2026-10-25: a compaction writes a boundary with a
null parent and keeps its file and its `sessionId`, in 7 of 7; a resumed session appends to its file
under its `sessionId`, its first new line with a parent, in 3 of 3; `/clear` starts a new file under
a new `sessionId`, while the process keeps the earlier id in its paths, in the owner's test of it.
Re-take it with `klarch transcript list --all-projects --limit all --agent-runs --json`, whose rows name each session's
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

## A Claude subagent file belongs to the session that dispatched it, found by its `sessionId` and the call its `meta.json` names `subject:subagent-file-attached-to-its-dispatcher`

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

- `relies-on` `design@transcript@transcript-session-split`

## Preserve unambiguous Claude handles and qualify provider collisions `subject:one-handle-per-session`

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

## Every kept line of a transcript is labelled by its fields, and a line no field places by a whole text or a leading tag the harness writes, never by a substring of its text `subject:transcript-labels-in-code`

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

## The transcript reader tolerates every line it does not know, and every run reports each one `subject:transcript-format-tolerated-and-reported`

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

- `relies-on` `design@model@a-failed-parse-is-loud`

## A value of the transcripts' format is classed on the inventory the reader's own files take, never on a pipeline written for the occasion `subject:format-classed-on-the-inventory`

Before a value outside the known sets is classed, its line kind is measured with
`cargo x transcript-kinds`: per place and kind, its count, its harness versions and each key with
its count, over every project's files the reader reads, labelled by the reader's own rows. The
nearest rival, a `find` and `jq` pipeline written for the occasion, is code no test runs: a `find`
with global depth options reads 42 of the 963 files the reader reads, the subagent files missed, as
the message of "[core] The line-type command of the transcript format head reads the subagent files
too" measured on the owner's machine on 2026-10-31. The inventory is the maintenance tool's, per
`design@xtask@a-local-task-is-the-maintenance-tool-s`.

## Report omissions in the selected sessions and leave the saved files unopened `subject:cut-text-reported`

`show` names each cut by file and line. `list` and `search` count the cuts
of the sessions selected by branch, date and owner text and send the reader
to `show`. They once named each. In a project with 521 sessions, 2609 notices
came before the first row, and an agent whose harness shortens output saw no
session at all. `--json` still names each. Include their children when read. Keep these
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

- `relies-on` `design@transcript@transcript-format-tolerated-and-reported`

## Hold the lines of one history file at a time `subject:one-file-in-memory`

One project had 4 GB of Claude Code transcripts. Parsed, all of them took
12.9 GB, and listing the sessions once ended the owner's own session when
the machine ran out of memory. The lines of all the files grow without
limit, and a list or a search uses little of them.

Read each file, take from it what the verb will use and let the rest go
before opening the next. `list` keeps what the owner typed and `search` the
entries that match. Every entry's cuts stay, because the header counts
them. The same two commands then peaked at 1.1 GB and 0.3 GB, most of it
for one file of 261 MB, and printed the same lines as before.

`cargo x transcript-kinds` counts the lines of every project and reads the
same way. It is the command to run before classing a value, so it must not
exhaust the machine either.

### What does `show` have to keep?

It displays the bytes that resolved the handle, per
`design@transcript@session-snapshot`. Whether a handle is ambiguous is
known only once every file is read. Keep the lines of each file with a
session the name could still mean, and of no other. A test on the name may
keep too much and never too little. Choosing a session whose lines are gone
is an error.

Children of a Codex session are found by their parent, which can be read
later, so `--subagents` keeps the entries of every child.

- `relies-on` `design@transcript@session-snapshot`

## A project's transcripts are the files whose first line ran in the project's root or under it `subject:transcript-directory-resolution`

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

## Confirm each review range before extracting it `subject:review-evidence`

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

- `relies-on` `design@transcript@session-snapshot`
- `relies-on` `design@transcript@one-handle-per-session`
