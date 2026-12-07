---
kind: design
---
# The restatement rule names no reader, so a document for readers outside the repository reads two ways under it

## Summary

`primer@where-knowledge-goes` restates a directive only where the restatement is no longer than a
pointer, and never restates more than one sentence of it. It names no reader, where
`primer@working-prose`, beside it, scopes the prose rules by who reads the text. A project that
generates a document for readers who cannot follow a pointer into its repository, copying whole
the decisions they must respect, met a reviewer who read the copies as breaking the rule and a
session that read the document as end-user text outside it.

## Details

### What

The instance: the workflow file
2026-12-04-ventus-backend-protocol-slice-4-klarch-workflow, W2. An adopting project generates,
from its protocol's types, a reference document for authors of backends in other languages. The
generating source copies each decision those authors must respect whole, each copy with a pointer
comment to its design head. A decision-record reviewer raised a possible conflict between the
project's new row of the knowledge table for that document and the restatement rule; the session
argued that the document is end-user text, as a README's usage contract is, and the project's
owner approved the row.

The texts, on main at `v0.11.0-412`:

- `path@agent-skills@content/PRIMER.md`, the restatement rule: "A directive is restated where it
  has to be delivered only when the restatement is no longer than a pointer to it ... More than one
  sentence of it is never restated: a partial copy drifts, and its reader takes it for the whole."
  Its one exception is "A whole text that the workflow's own build copies from one file into
  several installed texts", which a project's generator is not.
- The same file, the prose rules: "Text the product's end users read follows the product's own
  style contract ... The test is who reads the text, not where it is stored."
- The knowledge table's row "how a user can use a Component, and what to respect | its
  `README.md`", a user-facing home that the restatement rule neither includes nor excludes.

The head the rule states, `design@agent-skills@restatement-size-test`, gives two reasons: keeping
unrelated text out of a session's load, which concerns agent-facing text; and "A partial copy
drifts, and its reader takes it for the whole", which holds for any reader.

Suspected mechanism, in one sentence: the rule was argued for agent-facing text and states no
reader, so a text for readers who cannot follow a pointer is covered by its words and not by half
its reasons.

The shapes, none ranked by the record:

- the rule binds text the project's contributors read, and text for the product's users follows
  the project's own row; it keeps the load reason and drops the drift reason for user text, though
  a hand copy in a generating source drifts as any copy does;
- no change, each project's rows deciding; the instance shows a reviewer cannot tell whether such
  a row conflicts with the primer;
- a document for outside readers is a home of the user contract, as the README row is: the head
  holds the decision and its argument, the user text states the rule as the user meets it, and the
  two are two statements, not a restatement; what keeps the user text from drifting from the head
  is then the open part.

`rejected@agent-skills@directive-restated-everywhere` bounds every shape: none may bring back a
directive restated wherever it is delivered.

Re-entry point: the next change to `design@agent-skills@restatement-size-test` or to the
restatement rule of `primer@where-knowledge-goes` that changes which texts it binds or what counts
as a restatement, or the next review or retrospective that meets a document for readers outside the
repository under that rule. A change that bounds only the length of a restatement, as the one that
gave the head its bound by the context of the sessions that load the text did, decides neither
question.

### Why it matters

`design@agent-skills@no-two-installed-instructions-contradict` has each installed instruction say
what it requires plainly enough to follow; here a reviewer and a session read one sentence two
ways, and the project's own row cannot be judged against it. The fix narrows or reads
`design@agent-skills@restatement-size-test`.

### What would close it

A decision under `skill@knowledge-architect-design` on the reader the restatement rule binds, and
on how a document for outside readers keeps the decisions it states from drifting, written in
`design@agent-skills@restatement-size-test` and in the primer's sentence, or a ruling that the
sentence stays as it is, with the reason.
