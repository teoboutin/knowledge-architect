---
kind: design
---
# The split scout weighs the size of a changelog, which no split can divide and no session reads whole

## Summary

`agent@knowledge-architect-code-split-scout` reported `path@agent-skills@CHANGELOG.md` as a file
that holds a size signal, because a whole read of it was refused. A changelog is never the target of
a split, since its shape is fixed by the changelog's own decisions, and no work needs to read it
whole, since a session reads its `Next release` section and a released section never changes. The
scout's text does not say that the size signal of the module guidelines,
`design@agent-skills@module-split-guidelines`, is weighed over code alone, while
`design@agent-skills@code-split-scout` has the scout read the code a planned piece of work touches.

## Details

### What

The instance: the scout dispatched at the grounding of the design discussion on the consumer
interface, 2026-12, whose draft listed `path@agent-skills@CHANGELOG.md` among the files the work
writes into. The scout's report put the changelog first, as its "Entry 1", under "Signal for a
split, holding already: size.", quoting the refusal of a whole read ("File content (38867 tokens)
exceeds maximum allowed tokens (25000)"), then weighed it against a split itself: its shape fixed
by `design@knowledge-architect@changelog-per-published-crate` and
`design@knowledge-architect@changelog-section-fixed-at-release`, and the review reading only
`## Next release`. It routed the size to "Met outside the task", where the dispatching session
dropped it.

A changelog is no subject of the scout. It can never be the target of a split, since its shape is
fixed by those two heads: one changelog per published crate, and a released section that never
changes. It never needs to be read whole, since a session writes into its `Next release` section
and a review reads that section alone.

The texts involved, as the scout installs them:

- its section "What to read" reads "each module and each Component it writes into, changes or adds
  to", and the brief's file list holds every file the work writes, documents included;
- the module guidelines, `path@agent-skills@fragments/module-split.md`, hosted by the scout, the code-shape reviewer
  and the development skill, state "Size has one role: a file a session cannot read whole in one
  pass is a signal", in a list of signals that are all about code;
- a subject of a design home that grows too large is found by `cargo klarch worklist --out`, per
  `design@agent-skills@record-split-found-by-a-command`, which the scout's report itself cited when it
  also reported `path@agent-skills@docs/design/project-configuration.md`.

Suspected mechanism, in one sentence: the scout reads every file of the brief's list as a module,
because nothing in its text limits the module guidelines' size signal to a unit of code.

Not established: whether a scout dispatched with a list of code files alone would have weighed the
changelog; the brief that produced the instance listed it.

### Why it matters

Each such report spends a weighing and a routing in the dispatching session on a file whose split
nothing can make, and its "Met outside the task" item asks for an issue or a reason each time,
against `goal@session-orchestrates-the-work`, whose main session keeps its context for the design and
the decisions. A changelog that grows with every release meets the refusal on every later work that
writes an entry into it.

### What would close it

A change to the scout's text, in its section "What to read" or beside the module guidelines it
hosts, under `skill@knowledge-architect-agent-configuration`, stating that the size signal is
weighed over the units of code the work writes into, and never over a document such as a changelog,
a design home's subject being the command's to find; or the owner's word that no text is needed.

### Re-entry point

The next change to `path@agent-skills@content/agents/code-split-scout.md` or to
`path@agent-skills@fragments/module-split.md`, or the owner's word.
