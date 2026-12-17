---
kind: defect
---
# A record searcher takes a shell read the harness cut to a preview for its whole work list, and its report still passes the check

## Summary

Verify partial input reads beyond intact transport and verified output.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

At the design audit of slice 1 of `milestone@plans@history-commands`, two of the 25 record searchers
read their work list, `entries.md`, through a shell command whose output the harness found too
large: it saved the output to a file and showed a 2 KB preview. Neither agent opened the file. Each
graded every entry of its list having seen about a third of it, and `cargo klarch worklist --verify`
passed both reports. Every other searcher that met the same cut read the lines again another way.

## Details

### What

Measured from the transcripts of the audit's saved workflow run, on 2026-12-05, the two searchers'
transcripts under the session's `subagents/workflows/` directory:

- **agent 4**: `sed -n 400,1465p entries.md` on a work list of 1465 lines, 102,362 bytes; the
  harness answered "Output too large (75.5KB). Full output saved to: ..." with a 2 KB preview. The
  agent then read lines 798 to 885, 1301 to 1354 and a few short ranges, and filled its report. It
  saw about 40% of its list. Its peak context was 76,889 tokens.
- **agent 3**: `sed -n 400,1000p` on a list of 1734 lines, 123,266 bytes, cut the same way at 39.9 KB;
  it then read lines 489 to 535. It saw about 30% of its list. Peak 86,566 tokens.
- Neither was near its context limit, and both read almost nothing of the milestone document (0% and
  3%), so the size of the work is not the cause: their lists were within the range, 94k to 130k
  bytes, of the searchers that read theirs whole.
- The check confirms that each quotation is in its entry's text. A quotation can be found by a
  search without the entry being read whole, so the check cannot see the skip.
- Reproduction: run the saved workflow `knowledge-architect-record-search` on any work whose lists
  exceed the harness's shell output limit, then compare, per searcher, the lines of `entries.md` its
  transcript shows returned by a read with the file's length. The scripts that took the figures
  above are cover.py and reads.py in the scratch directory of that session, not committed.

### Why it matters

A verdict on an entry its searcher never read is reported as a read verdict, against
decision “seed-review” and the record search's purpose under
`goal@agents-get-a-complete-workflow`: an entry the work conflicts with can be graded `unrelated`
unseen, and the design audit then misses the gap. Nothing in the run reports it.

### What would close it

Every searcher's verdicts rest on a read of its whole list, by a fix chosen at its design discussion,
and a run of the measurement above showing each list read whole. Leads, not decided:

- the work list put into each searcher's context with no model between the file and the agent, so no
  read can be skipped; a workflow script has no filesystem access, so this needs a harness hook that
  adds the file to the agent's context as it starts, whose support is not verified;
- `cargo klarch worklist --verify` refusing a report unless the agent's transcript shows every line of
  its list returned by a read, through the transcript reader of `cargo klarch transcript`;
- the searcher's text telling it to read its list with the file-read tool in ranges, never through
  the shell;
- the searchers driven by a program of the project rather than by a saved workflow, each run as a
  non-interactive session of the harness, `claude -p`, its work list written into its prompt by
  that program: no model between the file and the agent, at the cost of a larger change to how the
  search is dispatched, and such a driver could also serve harnesses other than `claude`.

The size of the work, which `issue@query@a-slice-audit-s-work-may-stay-above-half-the-worklist-bound`
measures for a slice's audit, is a separate cause of the searchers' context and does not close this.
