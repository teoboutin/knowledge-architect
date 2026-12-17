---
kind: design
---
# A cut marker a command prints on a line of its own is named as a cut by the harness

## Summary

The reader names as a cut by the harness every `... (truncated <N> chars)` that opens a line of the
text of a tool line, or of an injected line other than a shell's or a command's output. A subagent's shell command whose output prints transcript text, such as the
reader's own tests or the reader run over a fixture, prints that marker on a line of its own, so
the header names a cut that does not exist, with a path a reader may try to open.

## Details

### What

- `design@transcript@cut-text-reported` reads the marker "only in a line its fields already place",
  and argues that "the line break before it keeps out an agent's quotation of the marker, which sits
  inside a sentence"; it excludes "The output of a command the owner ran", and no other command
  output. The pattern is the static `CUT_MARKER` of `path@transcript@src/reader/claude.rs`, at main
  `v0.11.0-412-g5c7aed39`: `\n\.\.\. \(truncated (\d+) chars(?:, full result in ([^)\n]+))?\)`.
- Measured on the owner's machine on 2026-12-01, by the session of the branch
  `what-becomes-an-ask`, built from main at `v0.10.0-529-gfb2cadfb`:
  `cargo klarch transcript list --containing "<words>"` printed three header lines opening
  "# cut by the harness:", two at line 300 of one subagent file, naming `/cache/tasks/w1.output` and
  no file, and one at line 73 of another, naming `/t/x.output`. Both source lines are
  `tool_result`s of a subagent's Bash command: line 300 the failure output of the `testing` crate's
  transcript tests, which prints the reader's header lines and fixture lines; line 73 the reader run
  over a fixture, whose output prints a transcript line holding
  `... (truncated 9 chars, full result in /t/x.output)` on a line of its own. The two paths are
  fixture values.

Instances:

- C1 of 2026-12-01-knowledge-architect-what-becomes-an-ask-klarch-workflow, the measurement above;
  its transcript reviewer reported the lines as a possible misreading, and the session spent a turn
  reproducing them.
- C2 of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow, built from main at
  `v0.10.0-384-g15d9ab75`: `transcript list --containing` printed 18 cut lines, some naming a bare
  `/t/x.output`; the file names no source line, so that these are this defect and not
  `issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out` is an assumption
  resting on the fixture path.
- C1 of 2026-11-27-knowledge-architect-changelog-command-slice-klarch-workflow, built from main at
  `v0.10.0-424-g863ad964`: `transcript list` printed, for other sessions' files, two cuts naming
  `/cache/tasks/w1.output` and `/t/x.output`, one with "no file named"; the same two fixture paths
  and the same "no file named" as the measurement above, so this defect, an assumption resting on
  those values, since the file names no source line.

The shapes, from the first file:

- **Narrow what is read as a cut** to the kinds of line where the harness writes the marker, a
  subagent's or a workflow's result and a task notification, which the head's measurement places
  every real marker in, after that measurement is taken again on the current harness versions; a
  shell command's `tool_result` excluded, whoever ran it.
- **Keep the reading**, and state in the head that a command's output that prints transcript text
  yields false notices, with the cost.

### Why it matters

A reviewer that trusts the header reads a session as holding less than it does, and may open a path
that names a fixture. It strains `design@transcript@cut-text-reported`, whose argument against a
quoted marker is false for a command's output. It shows in every session that runs the reader or
its tests, so in this repository's development sessions; a consumer project meets it only where an
agent's command prints transcript text.

### What would close it

The discussion of the re-entry point picks one of the two shapes, rewriting
`design@transcript@cut-text-reported` either way, and the shape is built with a test over a fixture
whose Bash result prints the marker on a line of its own.

### Suspected mechanism

The pattern requires only a line break before the marker, and a command's output, unlike an agent's
sentence, puts the transcript text it prints on lines of their own. Not established for the 18
lines of the second instance.

### Re-entry point

A design discussion under `skill@knowledge-architect-design` whose work changes what the header of
`transcript` prints, which can settle
`issue@transcript@the-header-names-the-cuts-of-sessions-a-filter-left-out` with it.
