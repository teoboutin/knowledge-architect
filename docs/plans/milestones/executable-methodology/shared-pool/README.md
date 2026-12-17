# Slice 2 — Share working files outside Git metadata

Read `milestone@plans@executable-methodology` first. Follow its “How the work is done”.

## Builds

1. Separate path resolution in `path@worktree-pool@src/pool.rs` from lease parsing and agent
   argument validation. Keep one path policy. Test the existing locations through this
   seam before switching. Put principal-worktree discovery behind the Git library.
2. Require the anchored ignore rule for /.knowledge-architect/worktrees/ before creating
   working files there. Have `write_ignore_rules` in `path@create@src/command.rs` supply it.
   Update this repository, setup, the project check and the mock projects in the activation
   commit. Where a caller has no project manifest, check the destination before allocation.
3. Switch creation and lookup together. Preserve lease exclusion across versions. Discover
   registered older worktrees through Git and the existing lease records. Validate the
   canonical parent, expected branch or slot and registry before any cleanup.
4. Update branch discovery in the transcript reader, the feature-worktree procedure,
   review scratch instructions and the documented paths. Run the tests from both worktrees.
   Keep the Git writes separate from ordinary file operations in the permission probe.

## Claims

- Open a feature from the principal checkout. Take from the feature, list from the
  principal checkout and release there. Exactly one lease must exist. Derive the slot
  from the caller's root instead and require the test to detect two pools.
- An old live lease cannot be reassigned. A dirty unleased slot stays untouched with a
  warning. A new take can still obtain a safe slot. Change the eligibility test to reuse
  the dirty slot and check the fixture catches the attempted reset before losing data.
- The checkout stays clean through a take, build, `cargo clean` and release. A missing
  ignore rule must refuse creation before any directory appears. An unexpected symlink
  must leave its target untouched. Skip preflight to demonstrate failure in a scratch clone.
- Create a child project under the printed scratch directory with `klarch init --vcs git`.
  Verify its Git root and run the checker there. Without creation of the child repository,
  the parent ignore rule must still prevent an invisible project.

## Fixtures

Use a disposable clone, a linked checkout outside that clone's working directory, a legacy
slot, an active feature, a lease with work in progress, an occupied destination and an
unregistered directory. Test an agent name that the current parser refuses. Build a
Cargo-configuration-sensitive fixture outside the pool to avoid parent configuration.

Probe skill discovery in the dispatcher before and after a worker enters a slot. Check
for duplicate discoveries with the dispatcher still in its original directory.

## Audit subjects

Read `Pool::open`, `Pool::worktrees`, `Pool::features`, `feature_path` and `feature_worktree`
in `path@worktree-pool@src/feature.rs` for the latter two, the take, release and prune paths,
`path@git@src/worktree.rs` and `path@git@src/listing.rs`. Check the ignore tests, the review skill's
scratch instructions and use of old paths in history discovery.

## Fails alone on

The same lease has two identities across checkouts, or an ordinary scratch write still
requires writing through the principal checkout's protected Git directory.

## Premises that expire

Legacy registrations can outlive the release. Never move or delete an active feature behind
its session. Retain the old path lookup while its registrations exist. Keep historical path
matching even after the working files have gone.

## What is already decided

Rewrite `design@worktree-pool@pool-location`,
`design@worktree-pool@feature-worktrees-under-the-common-directory`,
`design@worktree-pool@feature-worktree-verb`, `design@worktree-pool@scratch-per-agent-of-a-take`
and `design@worktree-pool@scratch-in-command`. Update `design@agent-skills@session-works-in-a-feature-worktree`,
`design@agent-skills@session-moves-in-by-cd` and `design@agent-skills@cargo-configuration-outside-the-pool`
for the path change. Preserve `design@worktree-pool@no-timeout-frees-a-lease` and
`design@worktree-pool@scratch-holds-a-workspace-of-its-own`. The project still sits above the
working directories. Cargo can still find the parent's configuration.

### Guard the move

Separate agent argument parsing and lease text from pool path calculation before moving
paths. Leave a dirty free slot intact and exercise refusal. Recovery still needs its own
decision. In a nested ignored scratch location, plain `klarch init` can still see the outer
repository. Run `klarch init --vcs git` inside a new child, then walk and check that project.
The probe succeeded with explicit Git creation and failed without it. Keep this fixture
independent of Rust workspace creation. Give reviewers the working invocation.

### Decisions to check at harvest

Revisit each premise below. Retain the rule wherever the reason still holds. Numbers name
current citing files to check alongside the decision. A dash means no other literal citation
in the scanned Markdown outside issue records and indexes. Repeat the lookup at execution.

| Record | Change to assess | Sites |
| --- | --- | --- |
| `design@worktree-pool@pool-location` | The ignored main checkout directory replaces the common directory and needs enforced ignore coverage. | 3, 4, 8, 10 |
| `design@worktree-pool@scratch-per-agent-of-a-take` | Per-agent scratch directories and take ids now need exclusive allocation outside the specified common directory. | — |
| `design@worktree-pool@scratch-in-command` | Change the fixed scratch root while keeping path selection in the command. | — |
| `design@worktree-pool@feature-worktrees-under-the-common-directory` | Feature worktrees must follow the pool out of Git metadata while retaining one clone-wide root. | 4, 8, 10 |
| `design@worktree-pool@feature-worktree-verb` | The feature command names the old path explicitly. Retain exclusive creation and the printed absolute path. | 4, 7, 8, 10, 13 |
| `design@agent-skills@cargo-configuration-outside-the-pool` | Retain external worktrees for Cargo configuration tests. Explicit main-checkout local.md loading changes the stated absence of local instructions outside the checkout. | 2, 3, 6, 8, 9 |
| `design@agent-skills@session-moves-in-by-cd` | The proposed pool leaves Git metadata. Replace the common-directory premise and specify explicit working directories where cd does not persist. | 1, 4, 7, 8 |
| `design@knowledge-architect@pool-component` | An ignored location in the main checkout replaces the common directory for working files. Revisit the stated purpose for slots and feature trees. | 5, 8, 12 |
| `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed` | Moving the pool to the main checkout invalidates the stated location. Retain native spelling for absolute output. | 11, 12, 13 |

1. `path@agent-skills@content/PRIMER.md`
2. `path@agent-skills@content/skills/review/SKILL.md`
3. `path@agent-skills@docs/design/reviews.md`
4. `path@agent-skills@docs/design/where-a-session-works.md`
5. `register@history@design`
6. `register@mutate@rejected`
7. `register@transcript@design`
8. `register@worktree-pool@design`
9. `register@worktree-pool@rejected`
10. `path@knowledge-architect@docs/design/components.md`
11. `milestone@plans@history-commands` (deliberation.md)
12. `milestone@plans@history-commands` (harvested/write-side-and-reword/README.md)
13. `path@knowledge-architect@docs/principles/the-tools.md`

## Decided design

### Placement and coexistence

| Purpose | Root for new files |
| --- | --- |
| Feature branches | Principal checkout under `path@knowledge-architect@.knowledge-architect/worktrees/features/` |
| Detached slots | Same worktrees directory under `slots/` |
| Per-agent scratch | Same worktrees directory under `scratch/` |
| Lease and take metadata | Git common directory under `klarch/` |

Keep the existing slot numbers and branch encoding. Reject ambiguous identities before
allocation. Reserve occupied numbers across both layouts. Use the registration of an
existing feature or slot until normal release and pruning permit retirement. Read scratch
paths for older takes at their original location. Do not equate release with permission
to delete scratch. Preserve the command's printed path contract.

The ignored parent costs a setup rule, which the owner accepts. The old location put even
source edits behind permission to write Git metadata. Placing working files under the
principal checkout preserves shared discovery. Git administration can still need permission.

### Investigation of the principal path

Which Git query can safely supply the root from a linked worktree?
The optional mapping in `path@git@src/repository.rs` serves transcript lookup and
can yield no answer on failure. The reachability query in `path@git@src/history.rs`
discards prunable rows. Their paths still matter for exclusive allocation.

A local probe with `git init --separate-git-dir` returned the metadata directory
in the first record of `git worktree list --porcelain -z`. Check the first path
against its working tree top and the calling repository's common directory before
using it. If Git gives no verifiable principal checkout, refuse allocation. Keep
the complete linked registry for occupancy checks. A lock seen in the listing
cannot grant a lease.

### Early review of slot identity

Two independent code readers examined the registry and the pool through
the first slot guards. Both found that keeping the registry from pool open
could lose a later lease during pruning. One also identified a stale prunable
row after a deleted slot was recreated within a take. Both fixtures failed on
the cached registry and passed with fresh discovery. The review also exposed
redirected metadata and an unchecked take id in lock text. Tests cover both.

The NUL-terminated listing requires Git 2.36, as the Git 2.36 release notes
record. The standalone pool README promised 2.31. The project's checker already
requires 2.38. The early read caught this before changing placement. Check again
at activation for registry freshness, path aliases and old lease exclusion.

## Harvest

Record `thread@executable-methodology@worktree-location` under the pool and feature location
heads. Update the Git query contract, checker ignore rule, setup and review instructions,
worktree README and branch discovery. Keep recovery of abandoned dirty work distinct from
choosing its location.

Update `design@knowledge-architect@pool-component` and
`design@agent-skills@session-works-in-a-feature-worktree`. Deliver the feature checkout
rule before the first edit. Check the CLI branch lookup when feature path resolution fails.
Report uncertainty where ignoring that failure would hide a session.

### Activation checks

What distinguishes a slot from an unrelated checkout at a familiar path?
Two independent reads of the activation changes found that a registration and
a stale record were insufficient. The first identified an unreserved checkout,
a stale take record and scratch tracked after release. The second showed that
an exclusive reservation can outlive the worktree it protected. In disposable
repositories the four cases lost files before the guards. The tests in
`path@worktree-pool@src/pool/placement.rs` preserve them with the guards.
A common-directory file excludes old allocators. A marker in the linked Git
directory binds reuse to a particular registration. Legacy slots have only
their state and registration. The legacy binary cannot list current slots
and its prune can refuse a scratch reservation. Use the current binary for
cleanup. No old working files move.

The project check and creation use the project root. Allocation checks the
principal checkout even when the caller's own rule passes. A linked checkout
outside the principal one exercised that distinction. In the before case,
a missing principal rule left both working files and metadata absent.
Under printed scratch, the parent ignored a plain child and creation refused.
Explicit Git creation gave the child a repository and its checker passed.

A disposable Cargo project took from a feature, listed from both checkouts,
built and cleaned in the principal checkout, feature and slot, and released
from the principal checkout. All three statuses stayed clean. The ordinary
scratch write survived release. Git administration and the report write were
separate operations. This host had unrestricted filesystem access, so this
does not measure an approval prompt. Codex CLI 0.177.4 app-server skill
discovery returned one fixture skill from the principal checkout before and
after a worker entered the slot, and one from the slot when queried there.
No model task was scored.
