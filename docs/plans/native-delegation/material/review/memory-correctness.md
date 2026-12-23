# Correctness review of 3b9514d82

Questions: does it work, and would the tests notice if it stopped? Does it
keep what people and other code rely on, for Claude Code and Codex,
including forks, subagents, handles, prefixes and the header?

I received some of the owner's messages in my context (Q1477, Q1478, the
request for a limit). I did not see the authoring conversation.

## Conclusion

`list`, `show` and `search` work. They stay within bounded memory on this
machine's real history and print the same sessions, entries, handles and
refusals as the parent revision. Two things need attention: `cargo x
transcript-kinds` still holds everything and exceeds 6 GB, and the tests
miss the requested order, the default limit and the original memory defect.

## Findings

### 1. `cargo x transcript-kinds` still exhausts memory (demonstrated, consequential)

`tools/xtask/src/transcript_kinds.rs:33` calls `Corpus::read_each` with
`|_| {}`, so it keeps every line of every file of every project. Built from
this revision and run under MemoryMax=6G, it was killed. The journal says
"The kernel OOM killer killed some processes in this unit", "6G memory peak",
after 3.6 s. I did not establish the peak it would reach without a limit.

This was so before the commit. But the commit edits this call and deletes
the issue `memory-during-transcript-discovery`, so nothing records the rest.
`crates/transcript/docs/open-issues/class-the-values-new-in-claude-code-2-1-354.md:18`
tells the next maintainer to run this very command first, uncapped. That can
end the owner's session again. `line_kinds(&corpus)` reads the lines, so it
would have to count per file. Otherwise an open issue and a warning are due.

### 2. No test fixes the order the owner asked for (demonstrated test gap)

Sorting by `first_timestamp` instead of `last_timestamp` (`command.rs`,
`list`) passes the transcript crate's tests, the `transcript` and
`transcript_redact` tests and xtask's `transcript_kinds` test. In the
fixtures both orders agree. A session opened days ago and still in use, the
case the design subject gives as the reason, could drop out of the 20.
A fixture with a long session that starts first and ends last would catch it.

### 3. Other faults the same tests miss (demonstrated test gaps)

| Mutation | Consequence |
| --- | --- |
| All files read before the first is handled, in `Corpus::read_each` | The original defect returns. `a_survey_lets_go_of_each_file` looks only at files already in the corpus. |
| `agent.file.lines` not released | Lines of all subagent files stay in memory. The test's fixture has no subagent. |
| Default `--limit` 20 made 1000 | The owner's limit disappears. No fixture has more than 20 sessions. |
| JSON `found` reports `shown` | A script is told a shortened list is whole. |
| Library check of `before` removed | A bad date is accepted from a library caller. The command line still refuses it. |
| Entries of unnamed Codex sessions kept under `show` | Memory only. |

The first four matter most. Caught: `--before` made inclusive, cuts of
dropped entries lost, Codex children released under `show --subagents`,
subagent entries not thinned, provider prefix ignored in `may_name`.

### 4. A recorded procedure now measures 20 sessions (demonstrated, small)

`crates/transcript/docs/design/general/the-transcripts.md:259` says to re-take
a measurement over every transcript with `klarch transcript list
--all-projects --json`. With 25 synthetic sessions the parent prints 25 rows
and this revision 20. JSON does say so in its new `sessions` header. Add
`--limit all` there. The handbook's two uses pass `--containing`. The recording
method mentions the limit, and the list itself says how many it found.

### 5. The header can name another first location (demonstrated, minor)

Subagent files are now surveyed after their own parent rather than after all
top-level files. "first at" for an unrecognised value, and the order of
"not JSON" lines, can therefore differ. Counts do not. Both locations are
true. The claim "printed the same lines as before" holds for sessions and
entries but not strictly for the header. No change needed.

## What I tried

**Old against new.** Release builds of the parent and this revision ran on 150
random synthetic histories, 12,684 pairs of commands (`diff2.py`, run with
`python3 -I diff2.py 150`; it needs both builds as `klarch-old` and
`klarch-new` beside it, which I removed). The histories held several sessions
per file, linked forks, compactions, repeated uuids, malformed lines, cut
texts, nested and ambiguous subagents, handles sharing 8 characters or
holding `#`, and Codex parents, children, missing parents and duplicate ids.
Commands were `list` with each earlier filter and `--limit all`, `search`
by role, tool and subagents, and `show` by handle, prefix, provider prefix,
empty and unknown names, with and without `--subagents`. Exit codes and output
were identical once row order, the new header line and finding 5 were set
aside. The script counted that ambiguity, forks, cuts and duplicates did occur.

**Real history, this revision, under MemoryMax=6G.**

| Command | Peak | Result |
| --- | --- | --- |
| `list --limit all` (520 sessions) | 1.12 GB | 520 distinct handles |
| `list --all-projects` | 1.34 GB | exit 0 |
| `search --subagents --tools` | 1.12 GB | exit 0 |
| `show --subagents` of the session with most subagents | 1.20 GB | exit 0 |
| `show` with a one-character prefix | 0.61 to 0.70 GB | exit 1 |

The design's 0.3 GB for a search does not hold with `--subagents --tools`.

**Tests.** The transcript crate, `transcript` and `transcript_redact` pass.

## Limits

I read `review_evidence` and its tests, and two mutations in its path were
caught, but I did not compare its output between revisions. I did not run the
whole gate, Windows, or a mutation against tests other than those named. A
short prefix keeps every matching file, so `show` has no fixed bound. It was
low here.
