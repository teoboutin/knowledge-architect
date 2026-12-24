**Verdict:** the documentation, result, coverage and correctness distinction is sound. Fix the worker-report example before integrating, because following it can lose a report or pass falsely.

## Defect: the cleanup trial is unsafe and can pass falsely
The passage is at `crates/knowledge/methodology/src/handbook/bundle/investigate.md:198` and in the generated copy, `.knowledge-architect/handbook/methods/investigate.md:191`. It says to try retrieving the report "after the worker's checkout has been released".

- **It can lose the report.** `cargo klarch worktree release --help` says release hands the slot's contents to the next take or prune, "which discards them unrecoverably". If the only copy is in the checkout, running this test on the real report puts it at risk. `review.md:68` says to collect material before release, but this passage neither repeats nor links that.
- **It can pass falsely.** Release doesn't erase the slot; the next take or prune does. A caller who opens the old checkout path straight after release may still find the file and conclude it survived. That is the same "one step too early" mistake the passage warns about.

**Suggested repair:** use a disposable sample, or save a copy first. Then retrieve it through the route the caller will really use, such as `operation show` or the take's scratch directory. Say that finding the file at its old path proves nothing.

## Minor: a missing lookup result is left unexplained
The "Did the scanner recognise this particular citation?" row doesn't say what a missing result means. The plan's version does: "an excluded file or the wrong revision". Without that, a reader may blame the scanner and start the source inspection this change aims to reduce. The scan limits at lines 154–163 partly cover this, so a short pointer would do.

## What holds up
- **Documented tools issue:** the table answers its three questions. `show` lists incoming references by file and line, as the text says. The design entry correctly leaves the cause and payoff of source inspections open.
- **Verification lapses issue:** the thaum example is reported accurately. The change teaches following a property through, but doesn't address the suspected cause: rules read at the start and needed later. That issue should stay open.
- **Published text:** the source and generated passages match, apart from the command placeholder and the source-only comment.

## Untested
- Whether agents inspect source less, or catch more lapses, with this wording.
- The release sequence: I relied on CLI help and the `release-relinquishes-the-slot` design entry, and ran no worker or release.
- The Codex and MCP routes.

I made no edits. I did run `cargo klarch check --staged`, which you may count as a gate; it reported no findings.
