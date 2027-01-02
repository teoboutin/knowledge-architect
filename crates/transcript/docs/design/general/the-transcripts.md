# Reading the transcripts

A transcript is the file in which Claude Code or Codex keeps one conversation with its agent.
How they store it is in `grounding-area@harnesses@stored-sessions`. These subjects explain what we make of it.

## What is `transcript` for, and where does it work? `subject:what-the-transcript-reader-is-for`

An agent reports its own work. To find out what the owner really said, or what was found and
then forgotten, someone else has to read the conversation. The owner called this review "probably the single best idea I got in this project".
Their three reasons are in `design@methodology@check-the-account-the-owner-received`.

Before October 2026 each reviewer wrote its own script. The owner: "this is a lot of work, and prone to mistakes". An earlier one had dropped
a message of theirs. They asked for a command that also serves other uses, "including surveys of past behaviors for example". In
about four weeks agents here ran it one to two thousand times, by two rough counts.

### What each reader needs from it

| Someone who | Needs |
| --- | --- |
| reviews what the owner was told | Who wrote each line, and a warning where something is missing |
| looks for why a choice was made | A way to find words in months of sessions |
| saves a discussion in Git | The exchange, without what surrounds it |
| surveys how agents behave | Every session, tool calls included |

### It is part of the product

Every project that uses our methods needs these readings. In our own maintenance tool it would have served this repository alone.

### It works whatever harness a project declares

The setting `[agents] harness` says which agent definitions to generate. Someone who has stopped using a harness can still
need its old sessions. So the command reads both stores. A missing one is passed over. Nobody weighed whether searching both should be the default.

It needs no manifest either. `design@cli@a-manifest-above-the-work-tree-is-another-repository-s` says what it takes for the project without one.

### Add to this reader before keeping a second record

In December 2026 we also kept a journal of our own commands and workers. After five days it held 4,734 entries, almost all copies of what the
transcripts had. It lacked the agents a session had started directly. The owner judged that it was "overengineered due to unsufficient thought
put into what are the responsibilities and tools of a transcript reviewer". Start from what a reader has to find out.

### Following the formats has a cost

The owner called this reader "quite the burden", since new kinds of metadata arrive "close to weekly, often more". On 16 December 2026 they wrote, "I can accept that
cost given all the other capabilities we are gaining." Those capabilities included running workers through tools of our own, which we do not do. So this is no settled answer on whether the reader is worth its upkeep.

What they said on 22 December speaks for the reader itself, in agreeing that we keep no journal: "The only truly valuable tool we have is being
able to easily discover, extract and render transcripts for investigation and storage in git history." Nobody has asked them since whether it is worth the cost.

They also expected it to "soon go down" as harnesses offer a stable interface to their sessions. In December 2026 the one of Codex was still experimental and left out what we need. See
`design@transcript@codex-history-source`.

## How does someone find a session, and what can an answer miss? `subject:finding-a-session-and-what-an-answer-misses`

`list` finds sessions, `search` finds lines and `show` prints a conversation. `list --containing` takes words the owner typed.
It is the way our reviewers use most to find a session.

### Which files belong to the project?

Those of sessions that started in the project, below it or in one of its worktrees. A reviewer working in a worktree has to find the sessions of the
main checkout. The last reviewer of the first version did not. We compare the directory that the session recorded. The name of its storage directory follows a rule of
Claude Code that can change. A worktree counts while Git confirms it, since another project can later stand at an old path.

A project that moved leaves its sessions under the old path. This repository did, and a search for the owner's
words missed most of them. `--all-projects` finds them.

### An empty answer says what was not searched

"Nobody said it" is a tempting reading of an empty result. It can also mean that the words are in a tool's result, in an agent's
file, in a dialog, in another case or under an old path. `list` and `search` now name what they left out, with the option that adds it.

A narrow question makes the misreading easier. The label `owner` covers what they typed as a message, and not what they queued while the agent worked or answered
in a dialog. So an empty `search --role owner` names the other labels that the owner's words can carry. It also says that `--branch` can miss a session, and
that Claude Code deletes old ones.

`--from` and `--to` read only what the owner typed and say so.

In `--containing`, `--from` and `--to` a space also matches a non-breaking space. A message of the owner once held one and was not found. `search` takes a regular
expression, where a space is only a space. Write `\s` there to match both.

On Windows the command can refuse, or answer from Codex alone, because it does not find the directory of Claude Code's sessions. See `issue@transcript@the-transcripts-of-a-windows-machine-can-be-missed`.

### A search can stay in one session

Agents who knew the session tried options such as `search --session`, and some went on to scripts of their own. The option now exists. It takes every name that
`show` takes, that of one agent included. An empty answer says that the other sessions were not searched. An unknown name is refused, since it would otherwise look like words that nobody said.
`--branch` and `--since` choose sessions too, so they are refused beside it.

### The list is short and puts the owner first

This project had 521 sessions when the owner asked for "only the few most recent sessions first". `list` prints 20, by the date of the last line, and says how
many there are. The number is a guess. The order is by last line because a session opened days ago can be the one in use.

Sessions without a message from the owner are left out and counted. In the owner's words, "The sessions worth accessing for transcript reviews and for
keeping in history are main sessions that exchanged with me so we should give those the most visibility." A command, an interrupt or an answer in a dialog
shows that they took part. A session with a line of unknown author stays too, because a new format could otherwise hide it.

### An agent opens by the name that `search` prints

`show <session>/<agent>` prints one agent, and bounds count in its own file. Before, a reader had to print all of a session's agents, 89 in one case.
If two share the short form, the answer gives their whole identifiers.

### What `list` does not read

For Claude Code it counts the files of agents and does not open them. They hold most of the bytes. Without them a list here took 4 seconds in place of 29. Something new in
such a file is therefore named by `show --subagents` and `search --subagents`, and not by `list`.

Codex is different. The parent of an agent is named inside the agent's own file, so `list` reads all of those files, and names what is new in them.

- `relies-on` `grounding@harnesses@session-files`

## Which sessions worked on a branch? `subject:branch-sessions-by-git-branch-or-worktree`

A review before a merge has to find every session behind the branch. Nothing in a stored session says so directly. `--branch` gives candidates.

### Two signs, and each can mislead

| Sign | When it is wrong |
| --- | --- |
| A line names the branch | The field gives the branch of the checkout. A session that only shared the checkout is listed. |
| A line was written in the feature worktree of the branch | Two branches such as `feat/x` and `feat+x` can use the same directory, one after the other. |

Either sign is enough. The second was added after a move by `cd` had left the branch field on `HEAD`. A
session that worked in some other worktree can carry neither and is missed. `issue@transcript@the-branch-filter-lists-and-misses-sessions` has the
cases met. They became rarer when sessions got a worktree each.

### A worktree can be gone

The worktree's path counts after its removal, and so does the path that older versions used. If Git cannot tell these paths, the command fails. Going on with the
branch field alone could lose a session without a word. Outside Git there are no such paths, and the branch field decides.

A Codex session without any branch is named, since the filter cannot judge it.

- `relies-on` `grounding@harnesses@a-branch-filter-can-miss-a-worktree-session`
- `relies-on` `design@worktree-pool@feature-worktree-verb`

## Reading one conversation: where to start, and what is missing from it `subject:conversation-view`

A long session is read in parts, by several readers. A reader who does not know that something was left out takes a part for the whole.

### Start and end at the owner's words or at a line

`--from` and `--to` take words the owner typed. A discussion usually begins and ends with them. `--from-line` and `--to-line` take the number that `search` prints. They came later, when a
reviewer had to extract 12,209 lines because the work began at a line of the agent.

### `--conversation` leaves out what was inserted

The owner asked for "A version with only the texts that were shown to owners, and not tool calls", to save a discussion. Reports of agents,
notifications and summaries made up nearly three quarters of one session. The option leaves them out and
ends with a count of each kind.

It keeps what might matter to the exchange:

- a line whose author we do not know, since the owner may have written it
- a compaction, since the agent may have forgotten what came before
- an aborted turn or an error of the API. Otherwise the agent's last words read as something it went on to do.
- an agent's assignment, which opens its conversation

We could have offered a choice of speakers. The owner's words come under several labels, such as `owner-answer` for a dialog and `owner-queued` for a message
typed while the agent works. Someone who listed `owner` and `agent` would lose the others and see no sign of it.

### What the harness cut is marked where it stands

Three reports once reached a session as previews of 2 KB. The transcript showed no sign of it. A reviewer found the
whole files, and one held what became its first major finding. So each cut text now carries a note. It gives the original size or the number of characters left out, whichever the harness recorded, and the file that holds the whole if one is named.
We do not open that file. It can lie outside the transcripts and may be gone.

These notes used to stand at the top, one line for each cut of the session. In December 2026 a single message was printed under 60 of them, and an
agent whose output is shortened saw 2,609 notices and no session. Now the top gives a count. `list` and `search` give only the count with `--json` too. One object for each cut put about 5,000 lines before the first session.

A command can print the mark of a cut from another file. Where the surroundings do not confirm it, the note says "possibly".

The count takes in the results that Codex shortened. They were about a third of all, and a search that found nothing did not mention them. Codex's own warning stands
in the text, so `show` adds a note only when the warning is below the lines it prints without `--full`. The whole output is usually in the `tool command` entry just above, which holds up to 64 KiB. `--tools --full` prints it and `search --tools` reads it.

### A quoted heading gets a mark

Agents quote earlier outputs, and with them headings such as `[L99 owner 2026-12-01 10:00]`. A reader would take what follows for the owner's words. In a conversation
saved to Git nobody has the original beside it. So `show` prints `> ` before a line of a text that has exactly this shape, and says at the end how many there were.
The text then differs from the original, unlike with a count alone. But a count does not tell which heading is false. `--json` keeps the text, since each
entry is an object there.

In December 2026 one message of an agent on our machine had such a line. The results of tools had thousands, because agents read transcripts with this command.

### What stays hidden without a sign

- **Progress messages stored as thinking** are dropped. In one session of 23 December 2026 there were 31. If they appear on the screen, a saved
  discussion lacks something the owner was told. Asked whether they see the short messages between tool calls, the owner said some but not all, and
  expected `show` to be right (Q1477, in `grounding@methodology@exchanges-with-the-owner`). That does not tell whether the ones they see are the ones we drop. Nobody has compared a screen with its file,
  or weighed a label of their own or a count in the header. Look again if someone remembers a message that `show` lacks.
- **Replies of a workflow's agents** are in a file we do not read, per `grounding@harnesses@session-files`. The session does not hold them, per `grounding@harnesses@a-claude-workflow-hides-its-agents-replies`.
- **The owner's words in a refusal** count as a tool's result. See `issue@transcript@owner-words-in-a-refused-tool-call`.

- `relies-on` `grounding@harnesses@texts-cut-from-a-session`

## Who wrote a line, and how do we know? `subject:each-printed-line-is-labelled-by-author`

Someone who quotes the owner relies on this. In the stored file most lines marked `user` are a tool's result or a text of the harness.
Each line we print carries a label.

| Label | Who wrote it |
| --- | --- |
| `owner`, `owner-queued`, `owner-answer`, `owner-command`, `owner-shell`, `owner-interrupt` | The person: a message, one sent while the agent worked, an answer in a dialog, a command, a command after `!`, a stop |
| `agent` | The agent of this file |
| `dispatch` | Whoever gave an agent its task |
| `injected <kind>` | The harness or another agent |
| `tool <name>` | A call or its result |
| `unattributed` | A prompt from a program such as `claude -p`. A person or a script can have written it. |
| `unlabelled` | We do not know. |

### Use the fields, and text only where there is none

A script that filtered by text dropped a message of the owner. Counting compactions by their marker also counted the messages that quoted it. So a
line takes the label that the harness's own fields give it. An owner who pastes `<system-reminder>` remains the owner.

Some lines have no such field, for instance many interrupts, commands with `!`, and `/compact`. There we read the whole text or the tag that the harness
writes first. Before saying that a field is missing, count the keys with `cargo x transcript-kinds`. An
issue once said that nothing marked an interrupt, and a count found the field.

### `owner` does not always mean the owner's own words

They may have accepted a suggestion, or edited a message whose first version is still there. We quote rulings from these lines, so a note stands beside the label:
`owner (accepted suggestion)` or `owner (replaced by L618)`. `--json` gives it as `owner_note`. The label stays `owner`, since `--role owner` would not find a line with
another one.

A message is replaced if a later one of the owner has the same parent. It looks simpler to mark every message that the end of the session does not lead back to. That would
have marked 140 messages on our machine, of which 7 were replaced. If the owner goes back several messages, only the first of those they abandoned gets the note. We have not met that case.

Two more fields may say that the owner did not type a message, and `transcript` does not show them. See `issue@transcript@an-owner-line-may-not-be-typed-by-the-owner`.

### The harness speaks in the agent's place

"You've hit your weekly limit" is stored like a reply of the agent, and we used to print it as one. It is `injected api-error` now. A message of the owner that the harness copied to an agent is
`injected copied-message`. The original is in the session's own file.

### In Codex the role alone says too little

A message with the role `user` can be a description of the environment. The completed `UserMessage` of an interactive session is the owner's. The history that an agent
inherits from its parent is not shown as the agent's own work.

### A request is no result

A call shows what was tried. Only the result says what happened, and only if the harness recorded it. `--json` keeps them apart, and gives the recorded
role beside the author.

- `relies-on` `grounding@harnesses@recorded-authorship`

## What happens when the format changes? `subject:transcript-format-tolerated-and-reported`

New kinds of line arrive with most releases of Claude Code. Stopping at the first one would break the command every week. Passing over it in silence could lose a message.
The owner asked to rely on the general shape "as long as we report anything not recognized so no one misses one such item".

### Ask for a report only where a message could hide

Until December 2026 every new kind asked for a report. Of 150 retrospectives, 41 carried one. Most of these kinds turned out to hold no message. Some reports did matter. They revealed the owner's
`!` commands, a model's refusals and the start of a fork. So we ask only where a line could hold a message or its author is unknown.

| What was met | What the header does |
| --- | --- |
| A new kind that holds a text, an unknown author, a line without a label, a damaged line, a file that does not say where it ran | Names it with its place and asks for a report |
| A new kind without a text | Counts it in one line with the others |
| A hole in the file, such as a call without a result or a last line half written | Names it. A session still running looks like this. |
| Something doubled, such as two Codex files of one thread or a line whose number goes back | Shows it and names it |

A text means several words, or anything under a name such as `content` or `prompt`. This asks too often rather than too rarely. A new field on a known line goes unnoticed, which is
how the marks of an accepted suggestion escaped us.

`design@methodology@unknown-transcript-data-is-reported-where-it-is-met` says why the request stands with the finding.

### One bad file must not hide the others

A single file without permission once removed the whole history of Claude Code from the answer. The command exited with 0 and
named neither the file nor the reason. Now each file that fails is named and the others are read. Whether the exit code should tell is open,
in `issue@transcript@an-unreadable-store-leaves-a-success-exit`.

### Rather show a message twice than not at all

We used to leave out both Codex files when they named the same thread, since we could not tell which one was right. A line whose number did not follow the last one was skipped too. The
header had a short note, and a search for the owner's words in them found nothing. A reviewer showed this with files written by hand. No real session is known to have either.

Now both files are read, the second under a name that ends in `#2`, and every line is read. A message with an image keeps its words. What stays out is an item
of Codex that repeats an earlier one with the same id and the same content. The reader of Claude Code still leaves out a line whose `uuid` the session already had, whatever
the line holds, and the header counts it. On 25 December 2026 none of the 728 sessions on our machine had one.

### Measure a new kind before calling it known

`cargo x transcript-kinds` counts every kind with its keys and versions, using the reader itself. A pipeline of `find` and `jq`
written for one occasion had read 42 of 963 files. The inventory serves the maintainers of this reader alone, so it stays in our own tool, as
`design@xtask@a-local-task-is-the-maintenance-tool-s` says.

Of an agent stored in two files, it counts only the file that the title of the agent names. If the
header reports a kind that the table lacks, look in the file that the header names.

- `relies-on` `grounding@harnesses@recorded-authorship`

## What is one session, and which agents belong to it? `subject:transcript-session-split`

One file is one session, except after a fork. We still look for boundaries inside a file.

### Where a session begins inside a file

It begins where the session id changes, and at a line without a parent that is no compaction. We built this because the owner believed that `/clear` went on in the same
file. A test showed that it does not, and the rule stayed since it is right in both cases. It proved useful for forks, whose file starts with a copy of the earlier conversation.

A reviewer once missed the work done after a fork. The words it searched for were in the copy, and nothing pointed to the rest. `list` now links the two parts, if the file declares
the fork and the first new line continues the last copied one. The ids alone would also join unrelated parts. A copy still appears as a session of its own, next to the original.

### Names

A session of Claude Code goes by the first eight characters of its id. If several share them, the later ones get `#2` and so on. A Codex session has `codex:` and its whole
id. In November 2026 no two ids on the machine began alike.

### Agents

An agent belongs to the session whose id its file carries. If a file holds several sessions with that id, the call that started the agent decides. No file
we measured needed that. Codex names the parent, and an agent started by another agent is shown with its immediate parent. One whose parent is missing is named and listed alone.

### Two files of one agent are read as one

Claude Code once stored 54 agents of a session twice, apparently when the session was forked. The short name of such an agent was refused as ambiguous, with the same identifier given twice. Its whole
identifier opened one of the two files without saying so, and a search could then miss words that only the other had.

Now each message is read once. The title names the file that has a `.meta.json`, since the other one says neither the type of the agent nor its task. What only the other
file holds comes at the end. The name of that file stands beside each such line, because the line numbers count in it. In the 54 pairs nothing was left to add. Files whose messages differ are known only from a test.

Two Codex files of one thread are treated otherwise, and nobody weighed making the two alike. See `design@transcript@transcript-format-tolerated-and-reported`.

- `relies-on` `grounding@harnesses@session-files`

## Why does a command hold one file at a time? `subject:one-file-in-memory`

On 23 December 2026 two reviewers ran `transcript list` within half a second of each other. Each kept every line of 4 GB of
transcripts. The machine ran out of memory, and the owner's session of the day before ended with the terminal. The owner asked for this repair "in priority".

### Keep what the command will use, and let the rest go

Read a file, take from it what will be printed or counted, and drop its lines before opening the next. The list then went from 12.9 GB to 1.1, with the
same output. The peak follows the largest single file. `cargo x transcript-kinds` reads the same way, since it is run over every project.

### `show` prints the bytes it chose from

Whether a name is ambiguous is known only after every file that could hold it was read. `show` keeps the lines of each file that the name could still mean. It does not open the chosen file
again, since a file that changed in between could hold another session at that place. We know of no case, only of a test that provoked it.

### One session opens without parsing the others

Parsing every session took most of the time of a `show`. The name of a file does not tell which sessions it holds, since a fork's file opens with a copy of the earlier session
under the old id. So we look for the first eight characters of the id anywhere in each file, and parse only the files that have them.
A mention in a conversation costs time and changes nothing.

Eight characters is what a handle keeps. Looking for more of the id would miss a session that begins alike, and `#2` could then name another session than in `list`.

These cases read more:

- a name that means no session or several reads everything, since the refusal names the files that could not be read
- a name with other characters than letters, digits and `-` reads everything, since JSON can write those in several ways. It could write a letter as
  `\u0063` too, and the wrong session would open. We know of no harness that does
- a name that begins like a Codex thread reads all files of Codex. The files of its agents and the notes about it can be anywhere in the store.

On 24 December 2026 we compared the two ways on one machine, with 2,263 names and prefixes that covered all 726 sessions of its projects. The answers were the same.
Each name went to a `show` that parses everything and to the new one, and the two outputs were compared. A reader did the same with 5,000 runs on made-up stores.
These times are the best of three, on a copy of the files that the system had in memory.

| `show` in this project, on a machine with 2.1 GB of such files | Parsing everything | Parsing what could match |
| --- | --- | --- |
| Median of 30 sessions of Claude Code | 2.4 s, 250 MB | 0.2 s, 93 MB |
| Slowest of the 30 | 2.4 s | 1.0 s |
| One Codex session | 2.4 s, 250 MB | 1.0 s, 234 MB |
| An unknown name | 2.4 s, 250 MB | 3.1 s, 279 MB |

An unknown name pays for both. That is the price of a complete refusal.

- `relies-on` `grounding@knowledge-architect@memory-exhaustion`

## Why do we read Codex's files rather than its interface? `subject:codex-history-source`

Codex offers an interface for stored sessions. In December 2026 we hoped to use it and leave the files alone.

### The interface left out what a review needs

It did not list the agents of a session, and it did not give the identifiers that join a call with its result. The conversation
itself agreed with the files. So we read the files. Combining both would count some events twice.

### When to look again

Once the interface gives agents and calls, prefer it. It would take over the work of following the format. Compare it with the files on one long session first.

- `relies-on` `grounding@harnesses@codex-history-discovery`
