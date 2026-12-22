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

## Cases a per-register check can miss

- Declare the same principle in two components. Include both in a
  partition and a tag selection. Both can answer without reporting
  the conflict even though the checker identifies both declarations.
- Point a reliance at a missing subject. Try a tag selection without
  a matching tag too. An ordinary empty result conceals the damage.
- Give an opportunity issue unreadable contents. Listing by kind
  can omit it silently while the register inventory still includes
  a row with a missing title.

## Work on a separate branch

Identify the invariants a caller needs to interpret the record.
Have Model establish them once, keeping observations available for
diagnostics. Review which checks belong there. Preserve the checker’s
ability to explain the repair. Keep policies over an intelligible record
in Check. Try a readable record with stale generated output to detect
accidental dependence on unrelated checks.

Consider `issue@model@the-structural-findings-might-be-checked-at-scan-time`
when choosing the validation boundary. Include the audit assignments
in `design@query@audit-inventory` alongside ordinary partitions.

Revisit `design@knowledge-architect@a-writer-refuses-over-an-incomplete-model`,
`design@query@reverse-lookup` and the expectations in partition tests.
Inspect both command and programmatic callers. Check guidance that
describes current limitations when the behaviour changes.
