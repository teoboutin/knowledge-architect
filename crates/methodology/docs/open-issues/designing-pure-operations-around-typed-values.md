---
kind: question
---
# How should the workflow teach the design of pure operations around typed values?

## Summary

Try the method below while redesigning knowledge-architect's workflow and refine it from real
work. Which parts should the development guidance teach to agents working in other projects,
and when should they use them?

## Details

### What

skill “knowledge-architect-development / discriminating-tests” already asks for pure logic and a
thin layer for side effects. An agent starting with a feature needs a way to find that division
before it has code whose faults it can inspect. Try starting with a meaningful operation, naming
the values on both sides of each decision and asking what must cross the program boundary.

### Why it matters

A test of which knowledge a reviewer needs should be possible with a few records and a request.
Requiring a whole project on disk for each case makes it expensive to explore combinations.
A convenient constructor that silently admits combinations the real reader cannot produce
makes the test hard to trust. Both costs matter when choosing a representation.

### What would close it

At the next reconsideration of development guidance, use examples from the refactor to decide
what to teach, where it applies and where a simpler design worked better. Record the decision
and carry the retained guidance into the workflow. Look for an ordinary query, an operation
that must wait on the outside world and a case where enforcing the split added cost. Whether
every external action benefits from a separate backend remains open.

## Supplement

### A method to try

- Name the **Model**, the facts the operation can use. Make inconsistent states unrepresentable
  where practical. Restrict construction, check remaining invariants at runtime and test a
  validator against deliberately inconsistent representations. For documentation, try a
  builder that adds a Component, a register and an entry with content, maintaining identities
  and derived indexes. Compare small examples with what the real reader constructs.
  A faithful model of an invalid document must still be able to describe its errors.
- Name the **Input**, what is requested. Parsing arguments, handling a button or interpreting
  a tool request can produce the same value. Another operation can construct it too.
- Write **Logic** as pure transformations of Models and Inputs into typed **Outcomes**.
  Let one operation consume another's Outcome. Give each function one meaningful task.
  Describe a composite task in terms of its immediate parts, keeping their implementation
  details inside them. Split where a part has a meaning and a test of its own.
- Centralize reading files, processes and other observations in the code that builds Models.
  Give **Render** a complete Outcome. It may cover a whole report, serialize it, print it,
  write a file or display a view. Keep decisions about what the result means, what must be
  shown and what may be deferred in Logic. Separate formats where that helps.
- For an operation that needs an external effect, try an **Action** describing the request,
  a **Backend** that performs it and an **Event** describing what happened. Test the pure
  transition by inspecting the Action and supplying an Event without performing the Action.
  In a review, keep a launch pending until confirmed. Preserve a completed report while
  releasing its worktree, so a failed release cannot lose the report.
- Test boundaries separately. Use real temporary files and Git repositories where practical.
  Consider substitutes for slow, costly or unavailable services and failures or event
  orderings that are hard to reproduce. Check whether a direct function suffices before
  introducing a trait, a state machine or another allocation.

These roles guide reasoning within an operation. They prescribe no crate split. Keep examples
where a literal application obscured the operation or incurred a measurable performance cost.
