# Register ownership and validation

Use the milestone `milestone@plans@project-foundations` and the typed readings (`spec@project-foundations@typed-foundations`).
Activate the register and validation together in the conforming history described by
structural migration (`spec@project-foundations@structural-migration`).

## Builds

Start with `path@check@src/check/lists.rs`, `path@create@src/command.rs` and `path@testing@tests/principles.rs`.
Include the affected test, audit and documentation files in the planned paths.

1. Register assumptions at the root. Support a single Markdown home or an indexed
   directory of subject files as for principles. Reserve the kind and its home against
   conflicting declarations. Resolve assumption entries and their register home without
   an anchor. Preserve the separate rule for citations inside goals.
2. Make creation supply the empty assumptions home with guidance on purpose. Update the
   existing principles introduction to describe defeasible guidance. Preserve existing
   files and flag collisions, including a consumer's existing custom register of the
   same name. Never infer permission to convert content from its pathname.
3. Render model problems in the checker. Require exactly one applicability list on
   principles and assumptions, with the label `**Applies to:**`. Accept component names
   or the wildcard alone. Diagnose the retired `**Constrains:**` form with a migration
   repair. Refuse misplaced lists and retain near-label and stray-list checks.
4. Permit designs, principles and assumptions on both sides of the optional
   `**Relies on:**` relationship. Preserve the final-block, unique target, no self-edge,
   resolved reference and preceding body citation requirements. Count a citation
   from an assumption as support for a rejected entry. Update diagnostic subjects
   and remedies to name the actual kind.
5. Update the tests, minimal fixture documents, generated indexes, public diagnostics
   and release notes alongside the respective rules. Check consumers of structured
   findings before changing their shape.

## Claims

- Extend the root-only cases in `path@testing@tests/principles.rs`. Verify equivalent
  file and directory homes, missing and duplicate homes, an entry outside the root,
  an anchored spelling, a goal citing the root home and a goal citing an individual
  assumption. Only the first of those two citations is valid.
- Exercise every ordered pair of permitted reliance kinds using distinct entries.
  Remove the body citation, use an unknown target, repeat an item, target self,
  append prose or put a list on a goal. Require the precise diagnostic at the affected
  site. Keep a rejected entry cited solely by an assumption, then move that citation
  into an issue and require the orphan finding.
- Give both applicable kinds a missing, empty, repeated, misspelled or misplaced list,
  an unknown component and a wildcard mixed with a name. Test a valid declaration
  beside a retired spelling, so ignoring the obsolete declaration cannot pass.
- Run creation twice in a temporary project. Expect refusal at the existing manifest
  on the second invocation and compare bytes. Separately test an existing project's
  manual upgrade with the migration instructions. Exercise the new reserved word
  as a project and component name as well as a custom register id. Check that
  adding a component creates no second assumptions home. Repeat with user prose
  already at the proposed path and verify preservation even on refusal.

## Fixtures

Start with the existing core mock plus a second component. Use the same slug in a
principle and an assumption. Add a consumer-declared heading register as a negative
control. Use an actual disposable checkout for creation and history checks.

## Audit subjects

Keep the shared rejected register for this change. A rejected alternative may
now be supported by several kinds and have several independent supporters.
Nesting it under one risks deleting a reason still needed by another. Check
`issue@knowledge-architect@a-rejected-entry-could-sit-under-the-head-it-lost-to`
on this example. Leave relocation and the broader search-cost question open.

Before expanding the test suites, examine `issue@testing@binary-rs-is-past-one-read`
and `issue@testing@checks-over-mocks-rs-is-past-one-read`. Check their triggers
against the actual edits. Place new independent cases in focused modules. Make any
necessary preparatory relocation separately before adding tests.


Inspect `path@model@src/tree/finding.rs`, `path@create@src/command.rs`,
`path@check@src/check/lists.rs`, `path@check@src/check/lists/finding.rs` and
`path@check@src/check/references.rs`. Check the distinction between diagnosing a
foreign home and removing it. Recheck wording in templates and any hard-coded
kind inventories in syntax detection, help and fixture builders.

## Fails alone on

A working root register whose name is still admitted as a custom kind, a wrong repair
that routes assumptions to goal-setting, or a stale rule that rejects valid reliance
in either direction prevents landing. An accepted historical spelling must never
silently disable applicability on the working tree.

## Premises that expire

The empty home is a structural adaptation. It carries no conclusion about which
assumptions this project needs. Record the implemented ownership and validation rules
now and defer substantive reclassification to Stage III. Continue with
exploration and selection (`spec@project-foundations@exploration-selection`).

## What is already decided

Extend `design@model@goal-register-carried-by-the-root-alone` where it describes
the inventory. Revise `design@check@labelled-lists-checked` and
`design@check@orphan-rejected-entry`. Preserve
`design@check@goals-home-cites-only-goals-and-root-homes` and
`design@create@init-keeps-existing-files`.
