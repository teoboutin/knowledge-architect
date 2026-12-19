# Reconsider the technical consequences `##design-consequences`

Use the milestone `plan@plans@project-foundations` after the methodology examination (`item@project-foundations@methodology-record`).
Keep the work on the coordinated branch.

## Builds

1. Combine the old foundation callers with the extended search findings and the actual
   change in commitments. Find uncited uses by searching for the affected concepts,
   assumptions and rejected alternatives. Partition by Component and within it by
   subject. Revisit decisions whose grounds, authority or behaviour change. Permit
   coherent local cleanup. Leave a comprehensive audit of unrelated design for later.
2. Start with `design@knowledge-architect@this-repository-s-consumer-interface`. Establish
   the intended consumers of each exposed surface, including gates and mutation libraries
   usable without the checker, history commands outside adopted projects and the remaining
   extension interfaces. Check actual dependencies and public paths. Update the affected
   consumer documentation and migration notes with what each consumer needs.
3. Reopen `design@knowledge-architect@version-lockstep` because its reason that library
   consumers also pin the checker no longer covers the intended audience. Compare the
   cost of moving otherwise unchanged crates against maintaining independently compatible
   versions, including internal exact pins. Distinguish the properties of current releases
   from assumptions about future consumers. Keep the existing release mechanism unless
   a separate decision changes it. Preserve release controls.
4. Reconcile platform portability with the actual platform and merge matrix. Revisit Git
   and history decisions for the difference between supported conditions and prohibited
   extensions. Keep the actual ancestry protection for rewrites. Reconcile the conditions
   for adoption with the requirements of individual tools and the ownership of files.
5. For each further affected Component examine the relevant implementation and actual
   callers. Correct displaced rationale and resolve discoveries against the new purposes.
   Compare shared premises across groups at the end. Use issues for independently valuable
   work outside the milestone, with the finding, possible directions and re-entry point.

## Claims

- Trace the former Git operation boundary through former crates/work/src/store.rs and
  former crates/orchestration/src/review/snapshot.rs. Follow their successors after Work retires. Check that callers can find
  the rule even though the old principle's component list omits them. A valid
  declaration can still be incomplete.

- Check the documented public surface against `path@cli@tests/public_paths.rs`, the crate
  documentation and a consumer build. A checker dependency hidden by the workspace
  should fail the independent consumption test below.
- Compare `design@knowledge-architect@blocking-jobs` with
  `design@knowledge-architect@platforms-served` and the actual CI definitions. A tested
  system need not block merging. Preserve which checks must pass before release.
- Verify `design@history@a-rewrite-refuses-a-merge-read-from-the-stored-parents`
  against the command and refusal tests. Removing a blanket exclusion must leave the
  refusal that prevents losing ancestry intact.

## Fixtures

Use a temporary Git repository outside the workspace with a minimal Cargo project and
no checker or project manifest. Link gates and mutate directly. Inspect the resolved
dependencies. Run a custom command gate, then a targeted substitution with a baseline
that passes and a command that fails on the mutant. Check the mutation verdict, then
compare the restored file byte for byte. Run a read-only history command with the built
CLI against the temporary branch. Use ordinary output or a regular log file for gates.

## Audit subjects

Examine root design on naming, packaging, releases, platform support, Component ownership
and tools, then each affected Component's design, consumers, tests and documentation.
Verify any purported new commitment against the original exchange. Track unresolved
conflicts separately from merely unsupported uses.

## Fails alone on

An argument can remain true of today's consumers but omit a newly intended use. Treat
the standalone consumer as an independent witness. If the code and established record
disagree, open an issue and determine which needs correction before relying on either.

## Premises that expire

A change to the actual dependency graph, consumer interface or intended support reopens
the corresponding tests. Give the relationship pass (`item@project-foundations@knowledge-relationships`)
the affected sources, decisions and outstanding changes in meaning.

## What is already decided

Start the audit with these decisions. Recheck their current scope before relying on them.

- `design@history@a-rewrite-refuses-a-merge-read-from-the-stored-parents`
- `design@knowledge-architect@blocking-jobs`
- `design@knowledge-architect@platforms-served`
- `design@knowledge-architect@this-repository-s-consumer-interface`
- `design@knowledge-architect@version-lockstep`
