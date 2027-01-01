---
kind: question
---
# Can a project use its own principle directly in a handbook extension?

The owner suggested using a project principle as a fragment. A method
about upgrading a consumer, for example, could include the project's
reasoning about migration at the point where a contributor acts on it,
along with a route back to the full design. The project chooses the
placement. Including every principle in every method would lose the
benefit of delivery at the right moment.

Today a fragment is a file among the project's handbook sources, so the
project has to keep a separate paraphrase. The two can contradict each
other after the design changes.

A project cannot use the fragments of our handbook either. Someone who writes a role for a reviewer of their own copies the parts that all our reviewers share, and compares them by hand after an upgrade.

## What to find out

- Reused text can lose a qualification that exists only in the enclosing
  subject. Try reading the resulting method without that subject and check
  whether the reader can tell when to follow the explanation.
- `klarch show principle@<id>` already gives a declaration on its own, with
  its source. The caller that reads the selected tree could resolve the
  requested ones and pass text and provenance to the assembler. See
  `path@check@src/check/handbook.rs` and `path@methodology@src/handbook.rs`.
  Compare with the inputs available at first adoption in
  `path@cli@src/create/setup/adopt.rs`.
- Check missing or ambiguous declarations, changes in the staged tree,
  historical editions and links relative to the original document.
- Decide how to keep quoted examples and literal fragment syntax in design
  prose from becoming assembly instructions.
- A principle should remain readable without first generating the handbook
  that uses it.
