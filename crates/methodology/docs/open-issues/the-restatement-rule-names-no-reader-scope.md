---
kind: design
---
# A document for the project's users that copies the decisions they must respect has no rule that keeps its copies from drifting

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

primer “where-knowledge-goes” binds only texts written for the project's developers: a text written
for its users is not bound by the restatement rule, per decision “restatement-size-test”
and `goal@each-statement-once-for-each-reader`. What keeps a user document that states the
decisions its readers must respect from drifting from the design heads that hold them is open.

## Details

### What

The instance: the workflow file
2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow, W2. An adopting project generates,
from its protocol's types, a reference document for authors of backends in other languages. The
generating source copies each decision those authors must respect whole, each copy with a pointer
comment to its design head. A decision-record reviewer raised a possible conflict between the
project's row of the knowledge table for that document and the restatement rule; the session argued
that the document is end-user text, as a README's usage contract is, and the project's owner
approved the row.

Which readers the rule binds is decided: the project's developers alone. A user document may state
a rule in its own shape and words, since it carries what a user must know to use the project, where
the head carries why the project works so. A copy in a user document still drifts from its head as
any copy does, and nothing in the workflow asks that a change of the head revisit it, beyond the
reference rule of primer “where-knowledge-goes” where the user document can hold a reference.

Suspected mechanism, in one sentence: the drift of a copy is a property of the copy, whoever reads
it, and the rules that bound it were written for developer texts only.

The shapes, none ranked by the record:

- the user document cites the head beside each statement it copies, which the reference rule then
  revisits on a change, where the document's format admits a reference;
- a generator that copies the head's text at build time, as the workflow's own fragments do;
- no rule, each project's rows deciding.

`rejected@methodology@directive-hand-copied-wherever-delivered` bounds every shape: none may bring back a
directive copied by hand, in more than one sentence, wherever it is delivered in developer texts.

Re-entry point: the next review or retrospective that meets a user document whose copy of a
decision drifted from its head.

### Why it matters

A user who follows a drifted copy acts against the decision the project holds, and no check or
review reports it, against `goal@documentation-stays-consistent`.

### What would close it

A decision under skill “knowledge-architect-design” on how a user document keeps the decisions it
states from drifting, or a ruling that each project's rows decide it, with the reason.
