---
kind: design
---
# No audit pass reads only the entries a change of the rules affects

## Summary

A version that changes the rules recorded content must meet names an audit axis's section in its
Migration entry, per `design@agent-skills@audit-triggers`, and that axis reads its whole corpus. A
change that affects a few entries of one kind then costs every adopting project a pass over all of
them. Should a Migration entry be able to name a pass narrowed to the entries the change affects?

## Details

### What

The instance: the change that named the grounds for a Component, recorded in
`design@agent-skills@component-cut-grounds`, changed a default criterion that each head arguing a
Component's existence reasons over. Its first draft had the Migration entry name "The design-record
axis", whose pass reads every design head, principle and rejected design of a project. The owner
judged that pass excessive for the Component heads alone, and the change took an exception of
`design@agent-skills@audit-triggers` instead, argued on the occasion that reads those heads. The
next change of the rules may have no such occasion.

The suspected mechanism, in one sentence: an audit axis's method selects its corpus by the kind of
entry, never by the rule a change touched, so a Migration entry can trigger only a whole axis.

The re-entry point: the design discussion of the next change whose Migration entry would name an
audit axis's section.

### Why it matters

A pass whose cost is out of proportion to what it changes is the cost
`rejected@agent-skills@head-repaired-only-when-touched` keeps open as a doubt on the owner's reading
time, and an owner who finds it too long may skip it, leaving the record under the old rules. It
strains `design@agent-skills@audit-triggers`.

### What would close it

A decision recorded in `design@agent-skills@audit-triggers` or the audit method: either a Migration
entry may name a pass narrowed to the entries a change affects, with how that selection is stated
and checked, or the whole-axis pass stays, with the reason.
