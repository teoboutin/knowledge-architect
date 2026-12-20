# Implement and verify a change

Establish what should change, what must keep working, the conditions
where those expectations hold and how users would notice a mistake.
Read the relevant decisions, callers and tests. [Investigate](../methods/investigate.md)
disagreements before forcing one to match another. These questions help
choose the work. They need no written answer for every edit.

## Adapt the design to the real code

Distinguish owner intent, the chosen design and its reasons, suggested
implementation and examples. Verify a snippet before relying on it.
Adapt a mistaken example while preserving intent. If a premise fails or
materially different solutions emerge, return to [design](../methods/design.md)
for the affected choice. Keep independent work moving.

When implementation leaves you a consequential choice, check the
reason for your preference against evidence and a plausible alternative.
[Preserve](../methods/record.md) what actually informed the choice
and what remains uncertain. A rationale supplied afterwards can make
an unexamined choice look settled.

Follow agreed structural preparation. If the change reveals new coupling,
decide whether to separate responsibilities, consolidate scattered logic
or change an interface. Keep substantial preparation independently
reviewable. Say what should remain equivalent and how to check. Preserve
worthwhile deferred improvements with the reason and what affects timing.

Let a reader follow one meaningful operation through subordinate operations
at a comparable level of detail. Extract a part when it has independent
meaning, a useful testing boundary or distracting detail. Check whether
the reader now has to follow more jumps to understand one invariant.

| Reader's question | Likely home |
| --- | --- |
| What does this operation do? | Names, types and structure |
| What must a caller know? | API documentation |
| Why does this mechanism work? | Nearby explanation |
| Why was it chosen? | Local explanation or shared design record |
| Which project-wide constraints matter? | Goals, principles and assumptions |
| How did it evolve? | History |

Check the [interface and migration](../references/architecture.md)
from the consumer's side, including old files, commands and callers outside
the tree. Change both sides together where practical. For temporary
adapters identify what will allow removal.

## Choose verification for a purpose

Ask what could go wrong under supported conditions and what would
distinguish that mistake from a correct result. Prefer excluding invalid
states by construction where practical. Otherwise look for an observable
violation and choose executions that could expose it.

Inspecting a new catalog row and its assembled output can settle a
particular edit. A test repeating the row adds little. A test that would
catch a class of omitted entries across future changes may earn its cost.
Use existing checks where they establish the property. When adding a test,
check that it reaches the relevant path and fails for the intended reason
on a plausible defect. See [test oracles](../references/oracles.md)
for reusable checks, independent comparisons and targeted mutation.

Distinguish the driver that exercises the behaviour from the oracle that
recognizes a mistake. When a defect escapes, did the tests reach the
situation? If they did, why did they accept the result?

For adverse conditions consider supporting, recovering, refusing, accepting
a limitation or removing the capability. Which promises still apply and
what could the user lose? Distinguish disposable state from entrusted work. Check what
the underlying tool itself guarantees. Public visibility alone establishes
no security promise. When fixes accumulate at a boundary, ask whether
the disputed condition arises in intended use and whether the capability
earns the cost. For instance, accepting arbitrary snapshots might require
reconstructing a history that callers could have supplied directly. Bring a doubtful goal to the owner.

Run applicable project checks before [independent review](../methods/review.md).
Explain residual uncertainty, including what could not run, and verify
repairs. The implementer owns mechanical verification.

## Present the changes for a reader

Preserve progress as you work. Shape the proposed history around what
a reviewer or later investigator needs to understand. For example, put
a regression test beside its fix when reading them together explains the
defect. Put equivalence checks before a refactor when running them on the
original helps establish what must survive.

Strongly prefer usable intermediate commits, especially buildable states
for investigation. Decide separately when the whole suite should pass.
A failing reproducer before a fix can be instructive. Follow the
[plan](../methods/plan.md) and project rules for shared history and
integration. Explain motivation and how to assess the change. Preserve
discoveries that matter to future decisions beyond the commit message.

## Project addition · rust

Read .knowledge-architect/development.md before editing Rust, even inside another task. Run cargo x gates with stdout unpiped. Check changes to CI or delivered guidance directly as well.
