---
kind: todo
---
# `worklist --verify` writes no view that gives each act verdict's entry once, nor one line per gap of `gaps.md`

## Summary

A passing `worklist --verify` writes one verdict file per subject, and at a design audit a `gaps.md`
that gives each gap with its entry's whole text. An entry graded against several subjects appears in
the act part of each of their files, and a session that acts on the search reads it once per
subject or deduplicates the files by a script; a session that sorts an audit's gaps reads every
entry's text or extracts the verdict lines by a script. Whether a compact view is written by the
command is a task for the owner to take in, per `design@knowledge-architect@shared-product-scope`.

## Details

### What

What the command writes, per `design@query@occasion-shaped-output` and
`design@query@verdicts-split-by-action`: one `verdicts-<subject>.md` per subject, its act part
giving each act verdict with its entry's text whole, and "The files stay one per subject"; at an
audit, `gaps.md`, "every verdict other than `constrains` and `unrelated` with its entry's text".
A verdict with a non-empty `owner-question` is an act verdict, so the owner questions sit in the
act parts, spread over the subjects.

Instances:

- C1 and the standing answer on tools set up of the workflow file of the discussion that planned
  the per-crate changelogs, 2026-11-26, main at `v0.10.0-339-g27afc4a6`: a search of 18 subjects
  gave 31 distinct act entries over per-subject files of about 9,000 lines; the session and a
  triage agent deduplicated them by hand with greps, and the session found the owner questions
  with a grep for a non-empty `owner-question:` field. The file asks for one file of the act
  verdicts, one row per entry with its subjects merged, and one of the verdicts carrying an owner
  question.
- C2 of the workflow file of thaum's second slice on invariant checks, 2026-12-02, checker 0.10.0:
  a slice audit's `gaps.md` held 44 gaps in 3365 lines, each with its entry's whole text; the
  session sorted them through an `awk` listing of entry, verdict, action and the `changed-since`
  mark per gap, without which it would have read the 3365 lines. The file asks for a
  one-line-per-gap index at the head of `gaps.md`, or `worklist --gaps <dir>` printing it.
- The standing answer on hand work of the workflow file of thaum's slice on announced costs,
  2026-11-26, checker 0.10.0: the session wrote an `awk` extraction of the verdict and reason
  lines of the 51 gaps of `gaps.md`, and names a brief view of it as serving the same need.
- The intake of 79 received files, 2026-12-07, main at `v0.11.0-412-g5c7aed39`: the 190 verdict
  files of its search hold, in their act parts, 215 entry sections for 114 distinct entries, about
  1.0 MB of the 1.5 MB of the files: the lines opening `=== ` between each file's
  `## Act verdicts` and `## Light verdicts`, counted, then counted again after `sort -u`.

The shapes the files name: files written by `--verify` beside the per-subject files, which keep
their role of `design@query@occasion-shaped-output`, a subject handed to an agent being that
subject's file; or a flag of `worklist` that prints the view on demand, a second command for a
question `--verify` answers, against `principle@one-computation-per-answer`. The file names and lines
would be internal, per `design@knowledge-architect@printed-output-internal-unless-named`.

### Why it matters

The views follow from the reports with no judgement, and each session that needs them builds them
by a script, which `design@knowledge-architect@shared-product-scope` gives a tool once the owner has
taken the task in. The act parts read whole cost a session's context the repeated entries: at the
intake above, 549 KB of the 992 KB of the act parts' entry sections repeat an entry an earlier file
already gave, counted over the sections opening `=== ` of the files read in sorted order.

### What would close it

The owner's decision on taking the task in. Taken in: a design discussion that adds the views to
the list of `design@query@occasion-shaped-output`, then the command, with a test in
`path@testing@tests/worklist_verify.rs` over a search whose two subjects share an act entry and
whose audit has two gaps. Not taken in: this entry closed, the decision stated in the commit that
deletes it.
