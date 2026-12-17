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
