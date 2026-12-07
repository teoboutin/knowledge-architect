---
kind: defect
---
# `worktree take` prints each skipped slot's warning once per agent it leases for

## Summary

A `klarch worktree take` of N agents, over a pool holding k free slots that `take` skips, prints
each of the k warnings N times on stderr, before its result: N times k lines for k facts.

## Details

### What

Seen twice, on this repository, by the sessions of 2026-12-06:

- C1 of 2026-12-06-knowledge-architect-plan-documents-thinning-klarch-workflow: a take of eight
  agents, three slots holding uncommitted changes, printed each warning "slot <n> is skipped: its
  tracked files differ from its HEAD…" eight times, 24 lines, beside one warning about a lease held
  over 24 hours;
- C2 of 2026-12-06-knowledge-architect-scout-units-klarch-workflow: a take of seven agents, three
  such slots, 21 lines.

The cause, read in `path@worktree-pool@src/take.rs`: the take leases its agents one at a time.
For each agent, `lease_one` walks every slot of the pool in `slot_order` and calls `reset_slot` on
each until one is taken. `reset_slot`, for a slot an earlier take made, asks `unrecorded_work`; where
it returns a reason, the slot is unlocked and "slot {n} is skipped: {why}" is pushed onto the
take's `warnings`. Nothing records within the take that slot n was judged and skipped, so the next
agent's `lease_one` judges it again and pushes the same line.

Reproduction, derived from the code above and not run: take one slot and release it, so the pool
holds a free slot an earlier take made; modify a tracked file in it; then run
`cargo klarch worktree take --agent a --agent b --agent c`: stderr holds the warning on that slot
three times. The test of the skip in `take.rs`, whose claim is "a free slot
whose tracked file is modified is skipped, its change kept", asserts that some warning starts with
"slot 1 is skipped: its tracked files differ" and counts none.

Ruled out: `list`, which the second file also names: `path@worktree-pool@src/list.rs` pushes no
warning. The warnings stay on stderr, as `design@worktree-pool@warnings-on-stderr` decides, and their
number is no named printed form, per `design@knowledge-architect@printed-output-internal-unless-named`.

### Why it matters

A session that copies the take's output into its agents' briefs reads 21 or 24 lines of stderr for
three facts before the result, and a slot skipped for a reason judged again once per agent costs a
`git` question per agent that answers nothing new.

### What would close it

The take judges and warns on each skipped slot once per run, with a test that a take of several
agents over one skipped slot prints its warning once, shown to discriminate by `cargo x mutate`.
