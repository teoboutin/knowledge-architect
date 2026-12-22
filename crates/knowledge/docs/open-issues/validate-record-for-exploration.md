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

Decide whether `id` belongs to exploration or supplies a diagnostic
during repair. Including it could prevent checking a name after writing
a forward citation. Exercise a plan containing unanswered questions and a proposed
name. It should remain explorable. Replace the proposed name with a
checked citation to a missing subject. That should prevent exploration
just as it would in a maintained design.

Decide whether `anchors` is exploration or a diagnostic for finding
missing homes. Today it can identify a missing directory and exit 1.
Preserve a way to diagnose that failure if exploration refuses earlier.
Distinguish a bad request from a failed verdict in the diagnostic even
when both return 2.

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
