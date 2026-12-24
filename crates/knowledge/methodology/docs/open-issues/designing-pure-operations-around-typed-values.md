---
kind: question
---
# Where does separating pure logic from effects help in practice?

The architecture reference now teaches the method. Compare its use
in real implementations, including cases where an extra boundary
would make the design harder to follow or materially slower. The
execution driver provides a starting example. Evaluate costs before
extending the shared guidance. The original proposal follows.

The proposal mentions a builder that makes small projects in code. The owner agreed on 19 December 2026 to extend our test helpers that way, and had thought of merging two
such projects, to test whether what holds in each still holds in both. Then they limited it: "I am not certain of the applicablity of this endeavour and of its feasibility. It does feel useful right now. Otherwise I think
there is little purpose of this builder over a mock project in the tree." So look for a test that a mock cannot serve before building one.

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
