---
kind: design
---
# A free slot whose tracked files differ from its HEAD is never cleaned by any verb of the pool

## Summary

`take` skips a slot whose tracked files differ from its HEAD, and `prune` skips it too, so no verb
of `klarch worktree` reaches it: every later take makes or takes another slot, and the skipped slot
keeps its disk and its build until someone resets it by hand. A session reset three such slots by
hand on the owner's word, saving each diff first. The owner took in the task of a verb for it.

## Details

### What

- The verbs on main are `take`, `release`, `list`, `prune` and `feature`. `take` skips the slot,
  removing its lease and warning on stderr, per `design@worktree-pool@take-resets-slot`, since "A
  tracked change is work no commit holds"; `prune --unused-for <days>` skips it and exits 1, per
  `design@worktree-pool@slot-pruning`, as the test
  `prune_skips_a_slot_with_tracked_changes_a_mutation_record_or_an_unreached_commit` in
  `path@worktree-pool@src/prune.rs` shows; `release --force` ends leases and resets nothing, per
  `design@worktree-pool@no-timeout-frees-a-lease`.
- The instance: C3 of the workflow file of the branch on the code-split scout's units, 2026-12-06.
  The owner asked the session to clean three slots that takes skipped, by C3; the file's summary
  says four. The session saved each slot's diff and ran `git reset --hard HEAD` in each slot. The
  same takes printed the three slots' warnings once per agent; that repetition is another finding of the same file.
- The proposal there: an owner-reserved verb that saves the slot's diff to its take directory and
  resets the slot, keeping its build.
- Constraints on the design:
  - `principle@a-tool-s-writes-lose-nothing-the-project-wrote`: a tracked change in a slot is not
    among the bytes a tool may reset, so the verb keeps what stands, such as the diff, and argues
    that under the principle;
  - `design@worktree-pool@slot-pruning`: `prune` deletes take directories, so a diff kept in one is
    deleted at the next prune that reaches it;
  - `design@worktree-pool@take-resets-slot`: a slot whose git directory holds a mutation record, or
    whose HEAD reaches a commit no ref reaches, is skipped for other reasons, which the verb either
    keeps refusing or answers apart;
  - `design@agent-skills@pool-deletions-are-the-owner-s`: a verb that discards a slot's changes is
    the owner's, named by no installed text as a session's step;
  - `principle@an-operation-in-git-s-terms-is-the-library-s`: the reset is a function of the `git`
    library.

The suspected mechanism, in one sentence: the pool skips what it cannot reset without loss, and no
verb offers the reset with its loss made explicit, so the slot leaves the pool's rotation for good.

Re-entry point: the next change to the verbs of `klarch worktree`, or the owner's word.

### Why it matters

Each skipped slot holds a full build that no take reuses, and the pool grows by one slot for each,
which `list` shows as disk; the clean is a recurring hand task the owner took in, per
`goal@tasks-a-tool-does-better-are-the-tool-s`. A reset by hand runs `git reset --hard`, an
operation that loses the slot's change unless the operator saves it first.

### What would close it

A design argued under `skill@knowledge-architect-design` for an owner-reserved verb of
`klarch worktree` that keeps each slot's tracked change and resets the slot, then the verb built
under `skill@knowledge-architect-development`; or the owner's word that the task is no longer taken
in, which deletes this entry.
