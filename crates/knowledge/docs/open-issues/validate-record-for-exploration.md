---
kind: task
---
# Establish a valid project record before exploration

Apply `principle@validate-before-exploration` to current readers,
including the selections handed to workers. The reasoning and
limits are in `design@knowledge@validity-for-exploration`.

## What is built

`show`, `list`, `id` and `partition` refuse while the first
three phases of the check find something anywhere in the project. That
covers unreadable sources, missing homes and broken or repeated
definitions. `path@testing@tests/broken_record.rs` tries each command on
two damaged records and one command on each of the others.

## What the three phases still let through

A citation, a declared reliance or a path that leads nowhere passes all
three. The checker reports it in the last phase.

- Point a reliance at a missing subject. Try a tag selection without
  a matching tag too. An ordinary empty result conceals the damage.
- Rename a subject and look up the new name while a passage still cites
  the old one.
- In a fresh docs-only project, a plan README cited a nonexistent
  design subject. `id` reported an unused name free and `list`
  answered too. After removing the generated principles file, `generate`
  recreated it and exited successfully despite the broken citation.
- An issue with a missing or misspelled kind is absent from
  `list issue --kind`, although its file could be read. Decide whether a
  value outside the declared ones belongs in the verdict.

`klarch show 'register@*@design' --tag implementation-gap` lists the
passages describing what callers get meanwhile. Narrow or retire each
as the behaviour changes.

Check the extension configuration first. An extension can change the
set of files represented by the model. See
`issue@knowledge-architect@a-typed-command-prints-and-exits-rather-than-returning-data`.

## Settle the boundary once for all readers

Include ordinary checked citations in prose and comments and checked
paths. Try renaming a subject while leaving an old citation in Rust.
The missing connection matters even if today's commands never follow it.

Try a forward citation before asking `id` whether a name is free.

Exercise a plan containing unanswered questions and a proposed name.
It should remain explorable. Replace the proposed name with a checked
citation to a missing subject. That should prevent exploration just as
it would in a maintained design.

Compare direct lookup with generation of the corresponding collections.
Do both withhold an answer over broken relations? Trace the inputs to
other generated files before extending this requirement to them.
Keep diagnosis available. Check the preconditions of each repair.

## Boundary trials before implementation

Check path ownership, existence and ignore rules. Try a planned path
after someone creates the file. Would the prompt to update the plan
also interrupt exploration during development? Compare a path through
a forbidden anchor that still reaches the right file with a citation
missing its backticks that disappears from reverse lookup.

Decide which ordinary Markdown links contribute to the represented
connections. A checked path and a fragment inside the current document
make different assertions.

Exercise recovery before changing the generator. These are risks
inferred from how the current outputs are assembled.

- Replay a commit with an outdated citation after a rename on main.
  Can the contributor recover an unrelated changelog conflict if the
  collections must be withheld? Try both manual generation and history
  replay. See `issue@check@a-generated-index-at-a-rebase-stop-cannot-always-be-regenerated`
  for a related failure under the earlier checks.
- Delete a generated collection that a README links to. Try a checked
  path to that collection too. If the missing output invalidates the
  input, requiring the verdict before recreating it can prevent repair.
  Investigate whether checking the prospective tree avoids that cycle.

## Work on a separate branch

The lookups call `complete_working_tree` in Model. `generate` and
`new-component` call it too, so extending it changes what a writer accepts.
Settle the recovery trials above first, or give the lookups a function of
their own that adds the relations. Leave the requested operation and
selection out of its inputs. Keep the underlying observations available
for diagnostics.

A reader making several queries against one immutable model could
cache the boolean result there. Compute it only after collecting all
inputs and resolving relationships. A new snapshot needs its own
verdict. Retain the observations for diagnostics even if the answer
is a single bit. A caller selecting a different area of the same model
has no reason to repeat validation.

Try the same damaged record with a lookup of an unrelated subject,
a full inventory and a partition. They should all reject that record
on the same grounds, even when the answer locally looks unambiguous.

Review which checks belong in the common verdict. Preserve the checker’s
ability to explain the repair. Keep policies over an intelligible record
in Check. Try a readable record with stale generated output to detect
accidental dependence on unrelated checks.

Consider `issue@model@the-structural-findings-might-be-checked-at-scan-time`
when choosing the validation boundary.

Revisit `design@check@a-writer-refuses-over-an-incomplete-model` and
`design@query@reverse-lookup`.
Inspect both command and programmatic callers. Check guidance that
describes current limitations when the behaviour changes.
