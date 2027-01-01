---
kind: question
---
# What would make a session check the claims of a commit message when it writes it?

A commit message states counts, search results, what a text says and what the owner decided.
No tool checks them. `cargo klarch commits` reads only the citations and the like,
per `design@check@a-commit-message-is-a-document`. The project record reviewer is asked to go through what the work states, commit messages
included. A false claim costs an amend or a rewrite if
someone notices, and misleads every later reader of the history otherwise.

Up to 0.12 our instructions required the check. "Before each commit, list every factual claim
its message makes … run or open each against the tree the commit holds … Writing the message
from memory of the work is where the false claims come from." Sessions read this at their start
and kept missing it. The handbook does not ask the writer for it.

## What sessions reported under the old rule

The reports are from this repository and from projects that used the workflow. Each number is of
sessions that reported at least one lapse.

| Sessions of | Reported a lapse | Known instances |
| --- | --- | --- |
| up to 24 October 2026 | 11 of 12 | |
| 25 to 31 October | 6 of 8, this repository alone | |
| 31 October to 7 November | 21 of 23 | at least 54 |
| 7 to 14 November | 19 of 26 | at least 50 |
| 14 to 25 November | 10 of 11 | at least 20 |
| 26 November to 7 December | 36 of 46, including false premises put to the owner | |

- **Repeating the rule did not end it.** We added it to the commit step of the development
  skill. Nine of the ten later sessions here still reported a lapse, at least one of them in a
  message about Rust code, which that step covered. We do not know whether that session had
  loaded the skill.
- **Nearly all were caught before the merge**, by the session or a reviewer. Two reached a main
  branch. One was a count that a reviewer had reported and the session repeated in two messages.
  The other became true after its commit.
- **Commit messages were the most common place.** Others were answers to the owner, designs,
  issues, plans, code comments and the briefs of reviewers. In one group four instances
  attributed something to the owner wrongly.

These are reports of sessions about themselves. They say neither how often the check was done
nor what happens under the handbook, which we have not counted. See
`design@knowledge@interpreting-reports`.

How the claims came to be wrong is worth knowing for whoever writes the cue.

- A search was cut short by a pipe or by `head`, and its result was read as complete.
- A history count ran in a shallow clone.
- A figure was older than the optimisation that the commit made.
- A claim was wider than what had been measured or read.
- A conclusion or a count from an agent was passed on without a look.
- Tests were said to pass on Windows and had not been run. Three failed.

## What we suspect

An instruction read once at the start of a long session is not recalled when it binds, and this
one binds at every commit. A cue at that moment might work better than a firmer rule. In published studies a sentence that says exactly
what to compare worked and a general call to ask did not, per `grounding@methodology@following-a-wrong-user`. The same
cue could serve two other habits.

- A commit or a push chained after a failing check.
  `design@knowledge-architect@rebase-merge-alone` says why no hook enforces that rule.
- The forms of a citation. Reports of 26 November to 7 December 2026 list about thirty slips
  with them, most of them ids or paths written bare in a commit message. `commits` finds those
  once the commit exists, and each costs an amend. No check finds a citation left out of an
  argument, which can hide what the argument depends on.

## Which cue, if any?

| Option | What to know |
| --- | --- |
| A line printed by `commits` that asks to check the claims | It comes after the commit, when an amend still repairs the message. The verdict says that it judged form and citations, per `design@check@meaning-of-a-pass`, and asks for nothing. Such a line has to stand above the verdict, since scripts may rely on the beginning of the last line, per `design@knowledge-architect@printed-output-internal-unless-named`. |
| A line printed by `check --staged` | It comes before the message is written. |
| A sentence in a method | It is read at the start, as the old rule was. |
| A commit hook | Our guidance cannot rely on one in another project. |
| None | Review caught nearly all of them. |

Four of seven session reports of 25 and 26 December 2026 tell of a claim to the owner that went beyond what was checked, and none of one in a commit message.
On 1 January 2027 the owner turned down a sentence that would ask agents to take each number from its source again before they state it, per `design@methodology@how-sure-is-a-number`. They also
did not want the last message of a branch to get a reader of its own, since rewriting a branch should not add steps to the work.
Discuss it with the owner when new reports show the lapse there, or earlier if they want to. They do not want a tool that tries to judge whether
what agents write is true, per `design@methodology@session-reports`.

An earlier version of this issue lists what sessions got wrong in each group, and names the
sessions of the last one.

    git show a5c70ed24:crates/knowledge/methodology/docs/open-issues/the-claim-check-of-a-commit-message-is-read-at-the-start-and-needed-at-each-commit.md
