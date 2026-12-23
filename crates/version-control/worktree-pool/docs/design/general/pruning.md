# Pruning

## `list` shows each slot and each take, and `prune` removes the free slots and the take directories unused for an age its caller states `subject:slot-pruning`

`list` shows each slot's lease, holder and age, its last take, its last kind, its last use and the
size of its `target/`, and each take directory with its age. Each field serves a choice the pool
leaves to the one who reads it: the last use and a take's age are what `--unused-for` compares, so
the age to state is read from them; the size of `target/` is the one cost of a stale slot; a lease
with its holder and its age shows a lease left by a holder that no longer runs, which only
`release --force` ends; the last take and kind show what a slot last built, which a kind word
prefers. The rival, a slot's path and lease alone, leaves each of those choices to a guess. `prune --unused-for <days>` removes,
through the `git` library, each free slot whose last use, the later of the two times of its state,
is older, then `git worktree prune`; and each take directory with its record whose take ended its
last lease that long ago, aged by the take's record, not the directory's modification time. It
never removes a leased slot, nor a take directory whose take still holds a lease.

A slot's removal is `remove_slot` of the `git` library, per `design@git@slot-operations`:
`git worktree remove` with `--force` given once, which removes the whole checkout whatever it holds,
its target directory, its private Git directory and a mutation record there included. It removes a
dirty free slot under the age rule, commits only its detached HEAD reached among them, since the
release relinquished them, per `design@worktree-pool@release-relinquishes-the-slot`; git may keep
their objects after the last reference to them is gone. Before it, `prune` establishes the slot's
identity as a take does, per `design@worktree-pool@take-resets-slot`, and skips a leased,
unidentified or unverifiable slot, a slot with missing or unreadable ownership or lease
information among them, and reports it, exiting 1. A single `--force` leaves git's lock standing:
git removes a locked worktree only under two, so a take that leases the slot between the check and
the removal still wins, and the removal fails. Scratch pruning stays separate: a take directory is
judged by its own age and lease, never by whether its slot was removed.

Nothing runs automatically: a stale slot costs disk alone, which `list` shows, and a command needs
no scheduler. `prune` deletes take directories that can hold a report's only copy, which cannot be
undone, so it is run by the owner or on the owner's word, per `goal@owner-direction-and-authority`, and
`--unused-for` takes no default: the one who runs it states the age, where a default such as 14
days lets a run with no age delete reports no one chose to delete.
