---
kind: design
---
# A filtered `transcript list` names in its header the cuts of sessions the filter left out

## Summary

The header of every verb of the transcript reader names each text the harness cut, over every file
the verb reads. A `list` filtered by branch or by words reads every file and lists a few sessions,
so its header names the cuts of sessions it excluded, before the rows asked for. Narrowing the
header to the listed sessions rewrites `design@transcript@cut-text-reported`.

## Details

### What

- `design@transcript@cut-text-reported`: "Every verb's header prints one line per such marker in a
  kept line its fields label injected or tool"; the header is taken over every file the verb reads,
  as the unrecognised values are, per `design@transcript@transcript-format-tolerated-and-reported`.
- Measured at the intake of 2026-11-14, on the owner's machine:
  `cargo klarch transcript list --branch planned-splits` lists two sessions, `80036d81` and
  `3e0588d2`, and its header prints 34 cut notices, in files of nine other sessions and of their
  subagents, 14 of them in one file, the transcript of session `221be2f0`; none is in a file of the
  two sessions listed, counted by `grep '^# cut'` over the output, grouped by file.

Instances:

- the session on the retrospective's standing questions, 2026-11-12, C2 of its workflow file:
  `transcript list --branch <branch>` and `--containing "<words>"` printed lines opening "# cut by
  the harness:" for subagent transcripts of other sessions, one naming "/t/x.output", before the one
  row that answered;
- the slice on the conformance check before the harvest, 2026-11-14, C1(b) of its workflow file:
  the same notices about other sessions' subagent files, "which the reader must skip";
- the branch that built the record search's saved workflow, 2026-11-16, C2 of its workflow file:
  each run of `transcript list` printed 19 lines opening "cut by the harness" for unrelated
  sessions;
- the branch that removed the test helpers' leftovers, 2026-11-25, C1 of its workflow file: the
  output of `list --branch` carried a line for each cut text of every session's subagent files, and
  the rows were read with `tail`; it proposes the cuts counted in one line, or only those of the
  sessions listed;
- the branch that let agents establish an intake's items, 2026-11-25, C1 of its workflow file:
  `transcript list --branch <branch>` printed 36 lines opening "# cut by the harness:" before the
  one session it listed;
- the slice on the changelog's checks, 2026-11-27, C1 of its workflow file: the listing's "cut by
  the harness" notes named, for several sessions, paths such as "/t/x.output" and "no file named",
  beside the unrecognised types, and a reviewer has to judge whether each note hides content;
- the slice on the changelog command, 2026-11-27, C1 of its workflow file: `transcript list`
  printed, for other sessions' files, two cuts whose output paths look wrong,
  "/cache/tasks/w1.output" and "/t/x.output", one with "no file named";
- the conversion to per-crate changelogs, 2026-11-29, C3 of its workflow file:
  `transcript list --branch <branch>` printed more than ten header lines, unrecognised types and
  "cut by the harness" notices about other sessions, two with paths that look malformed, before
  the one row the session needed;
- the slice that created `cargo-reader`, 2026-11-27, C2 of its workflow file, built from main at
  `v0.10.0-384-g15d9ab75`: `transcript list --containing` printed 18 "cut by the harness" lines
  about other sessions' files, some naming paths with no session directory, such as a bare
  `/t/x.output`, which may be
  `issue@transcript@a-marker-a-command-prints-is-read-as-a-cut-by-the-harness` instead;
- the branch that wrote the code-split scout's units in Rust terms, 2026-12-06, C4 of its workflow
  file, built from main at `v0.11.0-390-g65a3caa8`: `transcript list --branch` and `--containing`
  printed the harness's cuts of other sessions in their header.

The question the discussion answers is what a header is about. An unrecognised value is a fact
about the reader, true whichever session holds it, which argues for a header over every file read;
a cut text is a fact about one session's content, which a reader needs only for a session it reads.

The shapes: the header names the cuts of the listed sessions alone, the files' proposal; or no
change, since the notices are cheap, against which the run above carried 34 notices, every one
about a session it excluded.

The same discussion can settle `issue@transcript@a-persisted-tool-result-is-named-in-no-header`, a
second kind of cut the head does not name, and
`issue@transcript@a-marker-a-command-prints-is-read-as-a-cut-by-the-harness`, a marker the head
reads as a cut that is none.

Re-entry point: a design discussion under `skill@knowledge-architect-design` whose work changes what
the header of `transcript` prints.

### Why it matters

A reader of a filtered list reads notices about sessions it did not ask for before the rows it
asked for, and learns to skip the cut notices that `design@transcript@cut-text-reported` prints so
that a reviewer does not read a cut text as whole.

### What would close it

The discussion decides what a header covers, rewriting `design@transcript@cut-text-reported` or
keeping it with this cost stated, and the shape is built with a test over transcript fixtures in
which a filtered `list` excludes a session holding a cut text.
