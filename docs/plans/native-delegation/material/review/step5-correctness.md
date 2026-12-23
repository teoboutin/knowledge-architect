# Correctness review of 3cd356adf against 7940725fb

## Assignment

Does the changed code work, and would the tests notice if it stopped?
(1) `transcript show --conversation` for Claude Code and Codex.
(2) the handbook generator, which builds a published role and its agent
definitions from the same text.

An interruption stopped my first run. The results below come from complete
reruns. After the restart I also received one background line of
unestablished authorship, on whether progress messages are visible. I
did not use it.

## Conclusion

Both work on their main path. I found one behaviour defect (F1), one
risk for saved discussions (F2) and several gaps in the tests (F3, F4).

## Findings

### F1. Codex: the owner's interruption is left out (demonstrated, moderate)

`Label::in_conversation` (crates/transcript/src/reader.rs:103) keeps only
the injected kinds `unknown` and `compact-boundary`. The Codex reader
labels every `turn_aborted` as `injected turn-aborted`
(crates/transcript/src/reader/codex.rs, `observe`). Claude Code's
equivalent is `owner-interrupt`, which stays.

Case, synthetic files in `trial/`: owner "go", agent "I will delete it",
then `turn_aborted` with reason `interrupted`. The view ends at the
agent's statement and `# left out by --conversation: injected turn-aborted 1`.
The same event in a Claude session prints `owner-interrupt`.

A reader checking what the owner agreed to sees an uncontested
proposal. The count names the kind but not where it happened. The design
subject `conversation-view` says a line that may be the owner's stays.
On this machine all 9 `turn_aborted` records have reason `interrupted`,
2 of them in sessions the owner drives.

Uncertain: in a subagent's file the parent may have interrupted. I did
not establish which other reasons Codex can write.

### F2. A long line of uncertain author is cut (demonstrated, risk)

`injected unknown` stays because it may be the owner's, but `never_cut`
does not include it. Above 40 lines it prints 5 and "(40 lines omitted;
--full prints them)". Shown with a 45-line message of origin `channel`.
The cutting predates this change. What is new is the promise that the
line stays, and the command in record.md for saving a discussion, which
uses `--conversation --redact` without `--full`. The archive would lose
the text, with a notice in its place. `unlabelled` and `unattributed`
lines are not cut.

### F3. Tests of --conversation miss most of its choices (demonstrated)

Each mutation below built and passed the transcript crate's unit tests,
the `transcript` and `transcript_redact` integration tests and the cli
unit tests. I did not run the rest of the workspace against them.

| Mutation | Result |
| --- | --- |
| `unknown` no longer kept | caught |
| `compact-boundary` no longer kept | survived |
| `compact-summary` kept | survived |
| Codex `child-activity` and `turn-aborted` kept | survived |
| `shell-output` and `command-output` kept | survived |
| `unattributed`, `owner-interrupt`, `owner-shell`, `owner-command` dropped | survived |
| nothing counted when `--tools` is given | survived |
| left-out lines vanish uncounted when `--from`/`--to` is given | survived |

The most consequential are compaction summaries, which the design names
as a reason for the option, and the owner's commands and interrupts,
whose loss defeats it. No test runs the option on a Codex session. The
last row breaks the documented order of bounds and filter.

### F4. Nothing checks how a definition differs from its page (demonstrated, minor)

Two mutations of `assemble` (crates/knowledge/methodology/src/handbook.rs)
passed the methodology tests, the testing crate's `handbook` test and
the cli `init` test: giving definitions the page's sentence about where
links start, and removing the title from definitions. The first would
send an agent to wrong paths. The published page is well covered by an
exact comparison: dropping its conditions or misplacing its title was
caught. Comparing the committed edition with a regenerated one would
show a changed output as a diff, but not that it is wrong.

## What the work withstood

- 29 real sessions (Claude Code and Codex, with subagents). For each I
  compared the plain JSON output with `--conversation`. Kept lines were
  an ordered subset, and the counts equalled the missing lines by label
  every time. The exit code never differed. No owner, queued, agent,
  dispatch or unattributed line was lost.
- In the same Codex sessions, 425 peer reports and 673 activity lines
  went and all 644 owner messages stayed.
- No kept owner line I sampled opened with a harness tag, except 6 Codex
  question replies, which are the owner's.
- All 11 roles: the Claude and Codex definitions hold identical text.
  Each equals its published page once links are resolved and the link
  sentence is set aside. Every relative link resolves to a file.
- `klarch check` passes. Unmodified tests pass: 24 methodology and 61
  transcript unit tests, 50 transcript integration tests.

## Limits

- The 29 sessions are a sample. The Claude ones were mostly short.
- An owner's refusal of a tool call is a tool result, so it shows only
  with `--tools` and is not counted. This was so before. I found 4 such
  refusals here, none with words from the owner.
- I did not run the whole workspace suite or test Windows.

## Useful to know

`transcript list` reads every session of the project into memory. See
the measurement at the end. When memory ran out under a limit I set, it
reported "unavailable history" for Claude Code and still exited 0 with
the Codex sessions alone. This predates the change, but record.md now
sends readers to that command first.

Scripts: `stat.py` (comparison), `mut.py` (mutations), `trial/`
(synthetic histories). No private transcript text was kept.
## Measurement of transcript list

Under a 20 GB address-space limit, with this machine's history:

- Elapsed (wall clock) time (h:mm:ss or m:ss): 0:08.79
- Maximum resident set size (kbytes): 12932028
- limit set earlier: 12 GB, Claude Code history then unavailable
- the open issue `memory-during-transcript-discovery` in crates/transcript already covers the memory use
