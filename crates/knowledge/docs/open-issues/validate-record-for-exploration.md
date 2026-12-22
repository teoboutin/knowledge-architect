---
kind: task
---
# Establish a valid project record before exploration

Apply `principle@validate-before-exploration` to current readers,
including the selections handed to workers. The reasoning and
limits are in `design@knowledge@validity-for-exploration`.

## Where the current boundary falls short

- `issue@query@unreadable-input-disappears-from-lookup` demonstrates
  silent loss with both empty and nonempty results.
- The existing structural gate used for identifier lookup rejects
  a missing subject identifier but admits a reliance on a missing
  subject. The checker diagnoses that reference later.
- `design@query@register-partitions` describes local checks of the
  selected hierarchies. Exercise a broken register in an unselected
  component and verify refusal before any worker starts.
- `design@query@selection-by-tag` refuses a broken register within the
  requested scope alone.

`klarch show 'register@*@design' --tag implementation-gap` lists the
passages describing what callers get meanwhile. Narrow or retire each
as the behaviour changes.

The existing third phase already rejects duplicate principles.
Running it consistently would close that hole. It accepts a missing
reliance target, so the common function needs additional validation.
Check the extension configuration first. An extension can change the
set of files represented by the model. See
`issue@knowledge-architect@a-typed-command-trusts-its-caller-to-have-configured-the-manifest`.

In a fresh docs-only project, a plan README cited a nonexistent
design subject. The checker reported it. On that same tree `id`
reported an unused name free and `anchors` listed the homes. Both
exited successfully. After removing the generated principles file,
`generate` recreated it and exited successfully despite the broken
citation. This demonstrates that the verdict is missing even when
the particular answer may be correct.

## Cases a per-register check can miss

- Declare the same principle in two components. Include both in a
  partition and a tag selection. Both can answer without reporting
  the conflict even though the checker identifies both declarations.
- Point a reliance at a missing subject. Try a tag selection without
  a matching tag too. An ordinary empty result conceals the damage.
- Give an opportunity issue unreadable contents. Listing by kind
  can omit it silently while the register inventory still includes
  a row with a missing title.
- Remove the slug from a goal. The inventory flags it but a partition
  omits it. Try an unreadable heading file and an unreadable issue too.
- With a duplicate principle compare the silent partition with an
  unrelated subject lookup that cannot distinguish declared uses and
  an unrelated principle lookup that fails.

## Settle the boundary once for all readers

Include ordinary checked citations in prose and comments and checked
paths. Try renaming a subject while leaving an old citation in Rust.
The missing connection matters even if today's commands never follow it.

Apply the common verdict to `id` and `anchors`. Try a forward citation
before asking whether a name is free. Remove a required design home and
confirm that the checker still identifies its expected path when the
listing refuses. Also try an absent optional issue directory on a sound
record. A contributor still needs to know where the first issue belongs.

Exercise a plan containing unanswered questions and a proposed name.
It should remain explorable. Replace the proposed name with a checked
citation to a missing subject. That should prevent exploration just as
it would in a maintained design.

Compare direct lookup with generation of the corresponding collections.
Do both withhold an answer over broken relations? Trace the inputs to
other generated files before extending this requirement to them.
Keep diagnosis available. Check the preconditions of each repair.

Distinguish a bad request from a failed verdict in the diagnostic even
when both return 2.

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

Provide a single Model function establishing fitness for exploration
of the whole record. Leave the requested operation and selection out
of its inputs. Keep the underlying observations available for diagnostics.

A reader making several queries against one immutable model could
cache the boolean result there. Compute it only after collecting all
inputs and resolving relationships. A new snapshot needs its own
verdict. Retain the observations for diagnostics even if the answer
is a single bit. A caller selecting a different area of the same model
has no reason to repeat validation.

Try the same damaged record with a lookup of an unrelated subject,
a full inventory and a partition. They should all reject that record
on the same grounds, even when the answer locally looks unambiguous.
Also exercise a valid record with an invalid request to distinguish
a caller error from a failure of the common check.

Review which checks belong in the common verdict. Preserve the checker’s
ability to explain the repair. Keep policies over an intelligible record
in Check. Try a readable record with stale generated output to detect
accidental dependence on unrelated checks.

Consider `issue@model@the-structural-findings-might-be-checked-at-scan-time`
when choosing the validation boundary. Include the audit assignments
in `design@query@audit-inventory` alongside ordinary partitions.

Revisit `design@check@a-writer-refuses-over-an-incomplete-model`,
`design@query@reverse-lookup` and the expectations in partition tests.
Inspect both command and programmatic callers. Check guidance that
describes current limitations when the behaviour changes.
