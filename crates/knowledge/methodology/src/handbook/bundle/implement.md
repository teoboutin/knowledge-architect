# Implement and verify a change

Establish what should change, what must keep working, the conditions
where those expectations hold and how users would notice a mistake.
Read the relevant decisions, callers and tests. [Investigate](handbook:methods/investigate.md)
disagreements before forcing one to match another. These questions help
choose the work. They need no written answer for every edit.

When changing code, keep the documentation a caller relies on
accurate. See “Leave a route from the code to its reasons” below
for comments and citations. For a documentation-only edit, use
[Recording](handbook:methods/record.md).

## Adapt the design to the real code

%% See `design@methodology@technical-understanding`.
Distinguish owner intent, the chosen design and its reasons, suggested
implementation and examples. Verify a snippet before relying on it.
Correct incidental details while preserving agreed properties. If
an example is the only place a flag appears, check the discussion and
caller expectations before changing its spelling. If the distinction
matters and the agreement remains unclear, ask the owner.

%% See `design@methodology@plan-handoff`.
When working from a [plan](handbook:methods/plan.md), compare the next
step with the interfaces and callers you actually find. A renamed
function may be easy to follow. A lookup that now returns several
matches can invalidate a conversion that assumes a unique target.

Trace the consequences before choosing a workaround. Which other
conversions share the assumption?

With or without a plan, revisit the affected choice in
[design](handbook:methods/design.md) if a premise fails or materially
different solutions emerge. Keep independent work moving.

%% See `design@methodology@record-searched-before-the-work`.
When adapting an example or resolving a conflict, look for a choice
the design never had to address. For instance, using a library default
might silently decide what happens to malformed input. Check what
callers expect before adopting it.

%% See `design@methodology@grounds-for-a-choice`.
When implementation leaves you a consequential choice, check the
reason for your preference against evidence and a plausible alternative.
[Preserve](handbook:methods/record.md) what actually informed the choice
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

Check the [interface and migration](handbook:references/architecture.md)
from the consumer's side, including old files, commands and callers outside
the tree. Change both sides together where practical. For temporary
adapters identify what will allow removal.

%% See `design@methodology@code-change-reads-its-record`.
### Leave a route from the code to its reasons

Look for places where someone could simplify away behaviour the
project needs. Explain the local danger beside the code. If a design
subject explains the wider constraint, cite it there. Keep the contract
a caller needs in the API documentation.

For example, suppose an importer checks for an empty field before
parsing a number. The parser already rejects an empty field. Why keep
the check? Give the next editor the distinction the parser would
erase. Substitute the component anchor and design subject identifier
in this Rust example, keeping the backticks.

```rust
// An empty field means no reading. Letting the parser reject it
// would count a gap as corrupt data. See `design@<component>@<id>`.
```

A test for the distinction can cite that same subject. Someone changing
the policy can then find the test even if it lives in another component.
The built-in scan covers Markdown and Rust subject to project exclusions.
A comment in a shell script gives its reader a lead, but it will be
absent from reverse lookup.

Cite the issue that explains a workaround. When resolving it, check
which cases still need the workaround before removing either the code
or its explanation.

Ask what an editor would miss using ordinary code navigation. A list
of references on every caller can obscure the one that treats a missing
reading differently. Look especially for a caller making a consequential
choice on a result whose meaning is easy to mistake.

See [recording](handbook:methods/record.md) for choosing what to cite.

## What else could a repair change?

%% See `design@methodology@repair-decisions`.
A review finding, a failed check or a conflict while integrating
changes can introduce a new design choice. Even a small correction
can do this. Start by separating three questions.

| Question | Example |
| --- | --- |
| Observation · What happened? | The checker accepts an installed file, but the installer rewrites it. Can you reproduce both results on the same bytes? |
| Explanation · Why did it happen? | Perhaps the checker ignores differences in line endings. Start with identical files. Does the installer always write? Then vary just the line endings and compare both commands again. |
| Proposed repair · What would the change do? | Someone suggests normalising every file before comparison. Which differences should each command preserve or report? |

Follow the change to the people and programs that rely on the result.
Try a real local edit alongside the line ending difference. Can a
contributor still tell whether the installer will overwrite their work?

| What you discover | How to proceed |
| --- | --- |
| The message names the wrong file. The installer chose the right one. | Correct the message. Check the reported path against the file actually written. |
| The checker deliberately tolerates checkout conversions. An explicit installation promises exact bytes. | Preserve the difference. Explain the two promises where readers could confuse them. |
| The documented policy requires both commands to treat line endings alike. | Repair the comparison and exercise both callers with equivalent files and with a real edit. |
| Two plausible policies differ on which local edits the installer may replace. | Return to [design](handbook:methods/design.md) to settle what the project promises to preserve. |
| Each new use requires another exception to the overwrite rule. | Reconsider the feature with the owner. Could a simpler installation procedure avoid those exceptions? |
| You find a separate defect in another installer. | [Record](handbook:methods/record.md) how to reproduce it. Establish whether the current repair depends on solving it. |

Check the reported failure again and try other inputs that pass
through the changed code. Ask which conclusions from earlier
[review](handbook:methods/review.md) still hold. A new search for
files can affect commands that never showed the original symptom.

## What does unfinished code do today?

%% See `design@methodology@unfinished-behaviour`.
When considering a placeholder or temporary restriction, follow it
to someone who can observe it. What can they already do or establish?
What might they mistakenly believe?

| Situation | What to try |
| --- | --- |
| Unimplemented intention | If nobody needs a proposed command yet, keep the idea in a plan or [issue](handbook:methods/record.md) if worth pursuing. What would registering a command that always refuses accomplish today? |
| Established structure | If stage order already matters, make it observable and check the order. |
| Transitional mechanism | Try the adapter with the consumer that still needs it. Check what would allow removal. |
| Protective behaviour | If a scan skips unreadable files, let callers distinguish a partial inventory from a complete one. Refuse an operation that needs a complete inventory when you cannot supply it. |

Check the promises in API documentation, command help and examples.
If a converter skips tables, correct a claim that it converts every
document. Explain what happens to tables today.

### What can a test establish?

Suppose a game engine must run three stages in a fixed order.
The middle stage has no effects yet. An internal trace can show
that the engine reached it between the other two. Try swapping
two stages. Would the order test catch the mistake?

Now look at the same run through the player's event log. Reporting
that an effect expired just because the engine reached the expiry
stage would describe something that never happened. Try a turn with
nothing due to expire. The log should stay silent about expiry in
that case even after the stage gains behaviour.

### What might the next editor preserve by mistake?

A refusal added solely to mark unfinished work can look like a
guarantee. A later editor may keep it even after implementing the
missing behaviour. For a necessary guard, explain the risk it prevents.
If someone editing the code could mistake a temporary restriction for
a lasting rule, leave a nearby comment explaining when to revisit it.

If you inherit an unexplained refusal, look at callers, the design
record and the change that introduced it. Was it protecting someone
or simply marking unfinished work? Try the case it refused. If the
guard addressed a real risk, check that the replacement handles it
before removing the guard.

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
on a plausible defect. See [test oracles](handbook:references/oracles.md)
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

Run applicable project checks before [independent review](handbook:methods/review.md).
Explain residual uncertainty, including what could not run, and verify
repairs. The implementer owns mechanical verification.

## Present the changes for a reader

Preserve progress as you work. Shape the proposed history around what
a reviewer or later investigator needs to understand. For example, put
a regression test beside its fix when reading them together explains the
defect. Put equivalence checks before a refactor when running them on the
original helps establish what must survive.

In the [contribution history](handbook:methods/contribute.md), strongly
prefer usable intermediate commits, especially buildable states
for investigation. Decide separately when the whole suite should pass.
A failing reproducer before a fix can be instructive. Follow the
[plan](handbook:methods/plan.md) and project rules for shared history and
integration. Explain motivation and how to assess the change. Preserve
discoveries that matter to future decisions beyond the commit message.
