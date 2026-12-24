---
kind: opportunity
---
# Waiting for CI and merging has no command

`path@agent-config@handbook-src/integration.md` gives the steps of a merge as commands to copy. The longest is a loop of fifteen lines
that waits for the check of the commit you pushed. Another waits for Windows.

Sessions that wrote such a loop themselves got it wrong many times. They stopped on a skipped run or on one still in progress, took an
error of GitHub's server for a failed check, or waited 22 minutes for a run that a conflict with main had prevented. The loop we give handles these cases.
`design@knowledge-architect@ci-trigger-shape` lists the questions that mislead. A command would carry the same conditions with tests, and nobody would have to copy it.

The owner asked to record this idea and not to build it with the change that wrote the loop.

## Leads

- `cargo x ci-watch` could find the commit, wait for its check and exit with the result.
- GitHub refuses a merge that lacks the check or a part of main, so the command need not repeat that. Whether the work is ready still
  depends on the review.
- `gh run watch --help` mentioned an event for the end of a check suite on 2 December 2026, in place of asking again and again. We have not tried it.
