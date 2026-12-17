# knowledge-architect-orchestration

Internal coordination for knowledge-architect. Adopting projects use the
CLI package.

## Grounding

`path@orchestration@src/ground.rs` defines `SearchState`, `SearchReport`
and `Grounded`. Freeze the prepared worklist with its revision and original
work. Reserve actions in assignment order. Check each worker response
against that assignment before recording an accepted report. Publish the
whole set from the Work journal. After interruption load the search from
its action input and inspect the operation before continuing.

Append a final `## Demands` section after the ordinary report. Give one
line per demand in the form `- reference | demand`. For each remaining
graded reference give `- reference | none`. Use the literal word
`none`. Close with `## End demands`. Include substantive requirements
even for light verdicts and entries without a subject. The engine retains
those lines in the delivered report and supplies the ordinary report to
the existing verifier.

`path@orchestration@src/lib.rs` exports `CRATE_DIR`, `PACKAGE` and
`component_dir` for the binary's build and source checks.

## Worker execution

`path@orchestration@src/worker.rs` supplies `Assignment`, `Execution` and
`Run`. Use a stable operation id with the same assignment on retry.
Check warnings even when a report arrived. Inspect suspended operations
and their source material before continuing. For uncertain launches
match the pool's worker name to the operation id and check the recorded
process identity before releasing any slot.

`path@orchestration@src/ground/drive.rs` defines `Selection`,
`Grounding` and `Progress`. Save an initial selection once per search,
rebuild it on continuation and use the recorded ruling for revisions.
`path@orchestration@src/inspect.rs` returns bounded-delivery documents
from `candidates` and `inspect`. Inspect the overview for source digests.

Each launch stores its attempt and ordered worker events as JSON when the
backend returns normally. Read the report, question or failure source for
the process identity, session, cache observations, reply and exit status
where available. Replay checks the attempt and delivery again before
returning report text for verification, per `design@agents@worker-response`.

## Independent verification

Build a `ReviewScope` from the pinned snapshot and one `Subject` in
`path@orchestration@src/review.rs`. Preview its assignments before
calling `Pass::begin`. Reopen the saved pass with `Pass::load`. Give
`Pass::advance` a fresh capture function and the exact scratch inputs.
Read the returned Work, questions and warnings. Resolve the findings
and recheck after repairs per `design@orchestration@verification-pass`.
