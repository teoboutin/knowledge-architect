# Leases

## A lease is git's own lock file, created exclusively `subject:slot-lease`

A take leases a slot with `lock_worktree` of the `git` library, an exclusive create of the slot's
`locked` file, per `design@git@lease-file-owner`, holding three lines: the take id, the agent's
name and the time. Every slot is leased so, a slot the take just made included, and a take whose
create fails, because another take leased the slot first, moves to the next slot. git reads the
file as the worktree's lock, so `git worktree remove` refuses a leased slot unless `--force` is
given twice, and `git worktree prune` keeps its record.

The lease is exclusive, since the create is, per `design@git@lease-file-owner`, so two takes never
lease one slot, after which each would reset it under the other.

- `relies-on` `design@git@lease-file-owner`

## A release names the take whose leases it ends `subject:release-names-its-take`

`release <take id> [<slot>...]` removes each lease that holds that take id, or, given slots, the
leases of the named slots, and refuses a named slot whose lease holds another take id, judging
every named slot before it removes the first lease, so a refusal writes nothing. It reads a lease's
take id through `worktree_lock_holder`, so the pool never names git's lock file. It exits 1 where it
ended no lease, per `design@cli@exit-code-ladder`.

The nearest rival, a release named by slot alone, could not tell its own take's lease from
another's. The take id given as an option, `--take <take id>`, adds one word to every release that
names its take.

## A release relinquishes everything the slot holds, and its holder keeps what matters elsewhere first `subject:release-relinquishes-the-slot`

A slot is a disposable experimental checkout. Its release, by its holder, by a
dispatcher or forced on the owner's word, relinquishes the slot's contents:

| Relinquished at release | Kept by the pool |
| --- | --- |
| Tracked edits, staged content and entries hidden by `assume-unchanged` or `skip-worktree` | The checkout itself, reset by the next take |
| Commits made on the slot's detached HEAD | The assigned target directory, as a cache only |
| The record of a mutation run in the slot's private Git directory | Every ref, branch and the shared object store |
| Untracked and ignored files, nested repositories included | The take's scratch directories, per `design@worktree-pool@take-deletes-no-scratch` |

The rule holds for every slot, those made before it included, whatever it
was taken for. No age substitutes for a release, per
`design@worktree-pool@no-timeout-frees-a-lease`, and no location does either: only
a verified pool slot that no lease holds is reclaimed, per
`design@worktree-pool@take-resets-slot`. A holder keeps its findings in its report
or in its take's scratch before it returns. Durable work belongs on a branch, in a
feature worktree, per `design@worktree-pool@feature-worktree-verb`. A transcript
can help rebuild a file an agent wrote, but it cannot guarantee a result that
depended on external inputs or a nondeterministic command, so the release is the
boundary, not a recovery path. The holder agrees to disposal of the checkout contents under
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`.

The help of `take`, `release` and `prune` says that the contents are discarded,
since a caller may read nothing else first. A test compares it.

The owner chose this contract for every slot and applied it
to the existing slots, with no migration flag or grace lease: those slots had served
as throwaway checkouts. The first take or age-eligible prune can discard an old
slot's changes at once. A lease taken by an older binary protects its slot only
until it ends, and a caller still on an older binary meets the new reclamation once
any session of the clone runs the new one, so a user moves valuable work to a branch
before upgrading.

The rival, a slot skipped while it holds tracked edits, a mutation record or a
commit no ref reaches, left every forgotten edit to exclude its slot until a hand
freed it, each skip costing a cold build in a new slot. The other rival, asking
each worker to restore its edits before returning, adds a procedural step to every
experiment and a new way to fail at it. A slot recreated at each take keeps every
guarantee and loses the incremental build, per
`design@worktree-pool@slot-persistence`.

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `relies-on` `design@worktree-pool@no-timeout-frees-a-lease`

## No timeout frees a lease: a take skips a held slot and reports a lease older than 24 hours with its holder `subject:no-timeout-frees-a-lease`

A lease left by a session that ended without its release is never taken by a timeout. A take skips
it and takes or makes another slot, `list` shows it with its holder and its age, and a take prints
on stderr each lease of the pool older than 24 hours, with its holder, aged by the time the holder's
text holds. `release --force <slot>...` ends the named slots' leases whatever take holds them; it is
run by the owner or on the owner's word, per `goal@owner-direction-and-authority`, since the holder may still
run and the next take discards the slot's contents under it, which cannot be undone.

24 hours is longer than any review or audit pass the issue named in
`design@worktree-pool@slot-persistence` described, each held within one session.
An eight-hour warning could interrupt a long audit. Even after 24 hours,
confirm whether a job still holds the lease before recovering it.

A lease is written before Git resets the slot. If `take` itself was
interrupted, check that Git has finished there before releasing it. A clean
exit of the holder is no evidence either, as
`grounding@knowledge-architect@termination-evidence` explains.

The nearest rival, a lease stolen after a timeout, takes a slow agent's live lease, and the next
take discards the slot's contents under it; a stale lease costs one slot's disk, which `list` and the warning
show.
