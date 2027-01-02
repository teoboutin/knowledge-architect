# Slots

## Why keep slots, with their builds, between uses? `subject:slot-persistence`

A slot is a place to build freely. In December 2026 an agent told a reviewer
to avoid building in its slot. The owner answered that slots "are meant to allow local
builds, and the slots are permanent with a lock release mechanism so that this local
build can be reused. There should never be a need for explicit allowing of a
local build".

### What it cost to make a checkout for each reviewer

Before the pool, a branch usually paid for 10 to 15 cold builds, by the owner's count.
The dispatching session also made and removed the checkouts itself. The owner
proposed permanent ones, which would save builds and "the amount of actions
and choices the orchestrating session has to do".

In one trial, taking a slot again after a change to one file compiled 3 crates in place of 61.
We have not measured an ordinary week.

### It saves memory too, which is harder to get

The owner said on 22 December that building "takes cpu time, but it also takes vast amount of ram,
and that is a resource harder to acquire", and asked for that to be recorded. A later
build in the same slot is small. So slots would be worth keeping even if we could wait for every build.

The first builds are still large, and in a new batch they come together.

| Date in 2026 | What happened | What to keep in mind |
| --- | --- | --- |
| 7 November | Eleven reviewers built on a RAM-backed disk, 0.7 to 2.3 GB each. It filled up, and three builds failed. | Even a finished build uses memory there. Check where a checkout really lives. |
| 16 November | Eleven builds at once exhausted 30 GB of memory, and the machine restarted. | The owner's other programs were running too. The second attempt used 3 jobs per build and had those programs closed, so we cannot tell which helped. |
| 7 December | In a small cloud machine, building the checker in ten worktrees did not fit in memory. | They were made by hand, because the take failed on that Git, per `design@version-control@git-floor`. Ten new slots would have needed the same. |

The owner's advice for heavy builds is to build the slots one after another
and start the agents afterwards. An agent can start as soon as its own slot is ready. Only whoever
dispatches the agents knows what they will build. We used to
print a number of build jobs for each agent, the CPUs divided by the size of
the take. It counted neither memory nor other takes, so we dropped it.

Memory ran out twice more, on 21 and 23 December. Those times other programs
were the largest, per `grounding@knowledge-architect@memory-exhaustion`.

### Why not share one build between all checkouts?

- One target directory has one lock, so agents would wait for each other. Crates
  that depend on their own checkout would be rebuilt at every switch. We did not try it.
- A compiler cache such as `sccache` has to be set up by each user, and
  the owner did not want to rely on that. It also gives nothing to a new worktree that sets
  `CARGO_TARGET_DIR`, per `grounding@knowledge-architect@compiler-cache-key`. A slot keeps
  the same path, so it should miss once and hit afterwards, which we did not check.

### The cost is disk

On 24 December this clone had 20 slots, as many as were ever held at once, using
163 GB. Slots never disappear by themselves. See
`design@worktree-pool@prune-removes-old-slots-and-reports`.

- `relies-on` `design@knowledge-architect@a-build-is-tied-to-its-checkout`

## Why are slots numbered and not named after their reviewer? `subject:slot-naming`

The owner first proposed naming them after reviewers, since "you know who's
scratch dir it is, and no risk of overlap".

### Name the scratch directory instead

If a slot were named `correctness-1`, two sessions would compete for that one while others stood
free, and every name ever used would keep a build of its own. So any agent
takes any free slot, and the agent's name goes on its scratch directory. That
gives the owner what they wanted from the names.

A take uses the lowest free number and adds a slot only when none is free.

### A free slot may hold a small build or a large one

Reviewers who need only a part of the project build less than others. The owner proposed a "separation into whole builds vs partial
builds". For a while an agent could ask for a slot whose last user did the same kind of work. That option is gone, and a take
does not look at what a slot holds. See `issue@worktree-pool@a-full-build-may-get-a-slot-with-a-small-one`.

## How do we keep two agents out of one slot? `subject:slot-lease`

Several sessions take slots at the same moment. We have seen six takes in one
second. If two agents got the same slot, each would reset it under the other.

### The lease is a file only one take can create

A take creates the file `locked` in the slot's Git directory. The
creation fails if the file exists, and the take moves on to another slot. The file
holds the take, the agent and the time.

It is also the file by which Git knows that a worktree is locked. So `git worktree
remove` refuses a leased slot. `git worktree lock` would not do, per
`grounding@version-control@worktree-lock`. The numbers of new slots and the ids of
takes are chosen the same way.

Commands wait for one another, per `design@worktree-pool@one-command-at-a-time`. The creation is exclusive all the same, for
commands that go on without that lock and for versions up to 0.15.0.

### A release names the take

`release <take id>` ends all leases of that take. An agent that gets a slot number
wrong therefore cannot end someone else's lease. If any slot named with the id belongs to
another take, nothing is released.

### A take that fails ends its own leases, or names what stays

The caller of a failed take never received its id. If a lease stayed and nobody said so, they would learn it only from `list` or
from the warning after 24 hours. So the error names each lease that could not be ended and gives the `release` that ends it. The same holds
when nobody receives the output of a take, whose leases are then ended.

A take that leases a slot and then skips it can still succeed. Its caller gets the id, and does not expect it to hold a slot that no agent has.
A warning says so if the lease stayed. The command in it names the slot too, since the id alone would also end the leases in use. The first
version of the warning left the slot out, and in a trial the command then freed the slot of an agent too.

The error does not say that the other leases have ended. It did once without checking, and again in our first repair, which
forgot the skipped slots. We know of no project that met a lease left this way.

## Why do commands on the pool wait for one another? `subject:one-command-at-a-time`

Several sessions use the pool of one clone. A `release` can fail because a `prune` is just removing a slot that has nothing to do with
it, and the slots of the release then stay leased. Git has such gaps too, per `grounding@version-control@worktree-lock`.

### Each command waits for its turn

A command locks a file in the Git directory that all worktrees share, and the others wait. The system ends the lock when the process ends,
so a crash leaves nothing to clean up. The alternative was to repair each gap by itself. We knew of several, each needed
its own reasoning, and we could not tell how many were left. On 29 December 2026 six loops ran the commands of 0.15.0 without pause, one of them `prune`. 70 of 969 `list` and
26 of 736 `release` failed. With the lock none did, in about 900 commands.

In ordinary use a collision is rare and usually costs a second try. The owner sees the main benefit in our own tests, which failed at random and once stopped a
release. That is a reason to keep the mechanism small.

- **`list` ends its turn before it measures the builds**, which can take seconds.
- **`prune` takes a turn for each slot and each scratch directory**, since deleting a large build can take long. Whatever it knew before a turn can be outdated in it, so it asks
  again. A trial version that did not deleted the scratch directory of a take that was released while it waited.
- **There is no time limit.** Giving up would be one more failure for agents to handle, and a slow checkout in a large project would cause it. After two seconds
  the command says that it waits. A `post-checkout` hook that hangs, or that runs a `klarch worktree` command itself, blocks everyone until someone ends it.

### The lock replaces no lease

It lasts as long as a command, and a lease as long as the work of an agent. The lock also has gaps of its own.

- Git's own commands, Claude Code's worktrees and versions up to 0.15.0 do not know it. So our Git library asks for the list of worktrees again when
  a lock file went away under it. `klarch transcript` reads that list too, and takes no turn. A failed `git worktree add` is not repeated, though it can fail in a
  similar way. We saw that once, between two of our own commands with the lock taken away.
- Where the lock file cannot be written, as in a sandbox that protects `.git`, commands go on without it. Refusing would take `list` from an agent
  that may only read there.

- `relies-on` `grounding@version-control@worktree-lock`

## What still runs in a slot when it is released? `subject:release-names-what-still-runs`

A command can outlive the agent that started it. If its slot goes to someone else, it
writes into a checkout they are using. The session that releases the slot had to
remember to search for such commands.

### `release` names them and releases all the same

On Linux it lists the programs whose working directory is in a slot it is about to free, with their
number and command, on standard error. The exit code stays 0. Other slots of the take are
released as usual.

We weighed a refusal that an option would pass. It would protect the next holder better, since another
take can get the slot before anyone reads the warning. We chose the warning for these reasons.

- The search also finds harmless programs, such as the `tail` of `release … | tail` typed in the slot, or a shell someone left
  open there. A refusal would leave those slots leased until someone passed the option.
- `--force` could not be that option. It ends anybody's lease, and the owner decides on it.
- A release that passes would look like proof that nothing runs, which the search cannot give.

If a leftover command does harm a next holder in spite of the warning, reconsider. A take could
also pass over a free slot where a program still works.

### `prune` leaves the slot instead

Nobody waits for a slot that `prune` leaves, so skipping it costs only disk space.

### It says when it could not look

Silence would be read as an empty slot. So both commands say so on a system without `/proc`, and in a
sandbox or container, where they see only what runs inside. They recognise those by their process or user
namespace, per `grounding@knowledge-architect@termination-evidence`. A container that holds the whole project gets the
line at every release too.

The search leaves out the command itself and the programs that started it, so releasing from inside the slot names no shell of
yours. It cannot see an agent of the harness, a program that uses the slot from
elsewhere, or one of another user. The review method therefore asks the harness first.

- `relies-on` `grounding@knowledge-architect@termination-evidence`
- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`

## What if the holder of a slot never releases it? `subject:no-timeout-frees-a-lease`

A session can end without releasing its slots. From outside, it looks the same
as an agent in the middle of a long build. If we gave the slot to someone else
after a while and the agent was alive, two agents would write in one
checkout, and the reset would delete the first one's work.

### Leave the slot alone and say so

A take skips a held slot and uses another. It warns about any lease older than
24 hours and names the holder. `list` shows them all. A forgotten lease
costs the disk space of one slot, which is cheaper than being wrong. In 383 takes
here one lease was forgotten, for 28 hours.

24 hours is a judgement. It is longer than any review we had seen, and a
shorter limit would interrupt a long audit.

### Ending someone else's lease

`release --force` ends a lease whoever holds it. The owner decides that, since the
holder may still be running. Before doing it, check whether
a process still works in the slot. The end of the agent that took it does not show
that, as `grounding@knowledge-architect@termination-evidence` explains. If the
take itself was interrupted, check that Git has finished there too.

## What does an agent find in the slot it takes? `subject:take-resets-slot`

It finds the files of the commit it asked for, nothing else, and perhaps a
build in `target/`. The last holder may have left edits, commits, ignored files or a rebase
half done. See `design@worktree-pool@release-relinquishes-the-slot` for why all of it may go.

### Be sure that the slot is ours, then stop asking

A take deletes what it finds, so it first makes sure that the pool made
this checkout. A slot is a detached worktree at its numbered path, and a take leaves a
mark in its Git directory. Someone's own worktree at that path has no mark and
is left alone.

After that, the state the slot was left in is no reason to refuse it. We
used to refuse an unfinished merge or rebase, a sparse checkout and more, as
a protection for the next agent. Such a slot was then never used again,
and a sparse clone got no slots at all. The take now
clears those things, and writes every file of the commit even in a sparse clone. Git leaves some of them behind after a forced checkout, per
`grounding@version-control@unfinished-operations`. It also deletes an edit that `git merge --autostash`
had set aside, since the checkout would put it on the stash of every session.

One thing still stops it. A lock on the index or on HEAD can mean that a Git process is running in the slot.

### Check the result, not the steps

A `post-checkout` hook runs when Git checks out the files, and it can change them.
The take compares the files and HEAD with the commit afterwards. A reviewer
would otherwise judge another tree without knowing it.

The clean comes last. So a hook cannot prepare a slot: an
ignored file it writes, such as `.env`, is deleted. It stays in a feature worktree.

### A slot that could not be made was never released

A `post-checkout` hook can fail after Git has made a new slot, and may have
written files there. Nobody has given those up. The take
removes the new checkout only if it holds nothing but the commit. Otherwise it
leaves it and says so. Do not turn this into the forced removal that a released slot gets.

### Only `target/` is kept

Everything else that Git ignores goes too. An ignored settings file from one
experiment could change the result of the next. The build that stays may come from
another commit, or from a deliberately broken one. Let Cargo build
again before you treat a program there as evidence.

A take refuses a commit that tracks files under `target/`, since they
would mix with the kept build.

### One bad slot does not stop the others

A slot can be switched to a branch, or its directory deleted by hand. A take
skips it and says why, and `list` shows it as unusable. If someone holds it, the message says to
leave it alone. In a trial an agent followed the first version of
that message and detached another agent's slot. The holder's next commit then
reached no branch.

- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`
- `relies-on` `design@worktree-pool@slot-lease`
- `relies-on` `grounding@version-control@unfinished-operations`

## What does releasing a slot give up? `subject:release-relinquishes-the-slot`

A slot is a checkout for experiments. An agent takes one, edits, builds and
commits in it as it likes, then releases it. From then on nothing in the slot
is protected except the build cache.

| Given up | Kept |
| --- | --- |
| Edits, staged or not, including those hidden from `git status` | The checkout, which the next take resets |
| Commits made on the detached HEAD | Every branch and other ref |
| Untracked and ignored files, and repositories inside the slot | The target directory, as a cache |
| The record of a mutation run | The scratch directories, per `design@worktree-pool@take-deletes-no-scratch` |

Put a finding in the report or in scratch before releasing. Work that has to
last belongs on a branch in a feature worktree.

### Why not keep a slot that still holds something?

We did at first. A take skipped any slot with an edit or an unreached commit.
On 5 December 2026 a reworded branch made all 14 free slots look like that,
and the take built two more. The next day three slots were skipped for modified
files, and the owner said to clean them. Each skipped slot costs a cold build,
and someone has to decide what was in it. A new checkout for every take would need no such rule, and would lose every
build. See `design@worktree-pool@slot-persistence`.

On 18 December the owner proposed to treat slots as "fully throwable, as soon as they get unlocked". The agent advised to
spare the slots that existed then, and they decided to include them, since these too had "only been used as throwable".
They added that an edit can often be rebuilt from the transcript, as they had done that day. That fails for a
result that came from outside, or from a command that gives another answer the next
time. We know of nobody who has missed something from a released slot.

Asking each agent to restore its edits before releasing would add a step to
every experiment, and a new way to fail.

### No further permission is needed

The take that resets a released slot does not ask the owner. They settled that on 18 December for all slots. Our earlier caution rested
on "relatively wrong premises", they said, "that these slots
can hold valuable content and that deletion is an irreversible action that must go to
the owner".
Only a slot the pool can identify as its own, with no holder, is reset. Its age
or its location is not enough. See `design@worktree-pool@take-resets-slot`.

The help of `take`, `release` and `prune` says that the contents go, since
a caller may read nothing else.

## How are old slots and reports cleared? `subject:prune-removes-old-slots-and-reports`

Slots keep their builds, and a build can take tens of gigabytes. Nothing is
cleared automatically, so someone decides from time to time with `list` and
`prune`.

### `list` shows what the choice needs

For each slot it shows who holds it and since when, its last use and the size of
its build. For each take it shows the age. These are the ages `prune` compares.

### `prune` removes what has not been used for a stated time

It removes free slots whole, and the scratch directories of takes that ended
that long ago. It leaves a slot or a take that is still held. It skips a slot
it cannot identify, or one where a program still works, and says so.

Agents prune without asking, and a program can outlive the release of its slot. In a trial one was left
in a deleted directory. `prune` uses the search of
`design@worktree-pool@release-names-what-still-runs`. Where that cannot see everything, it says so and
prunes, since a sandbox would otherwise never free a slot.

The caller states the age. With a default, someone who left the option out would delete
reports nobody had chosen to delete.

`--slots-only` leaves every scratch directory. The ages stay recorded, so a later `prune` can still
clear them.

It acts at once, unlike the `history` commands, which show a plan first. `--dry-run` names what would go, with sizes and the place of each scratch directory, for
whoever has to be asked. `list` shows no size for scratch.

### Who may run it?

An agent may remove free slots after looking at `list`. It asks the owner before deleting a scratch
directory that another session made, since that can hold the only copy of a report. The owner allowed
this on 24 December 2026.

Before that, our texts said that only the owner could decide to prune. No one had asked for it. The owner had agreed to the
command itself, in a proposal that did not say who may run it, and agents derived the rest. The owner's own comparison was with
a scratchpad cleared on a timer.

Every take leaves a scratch directory. With one age for both, removing old slots usually meant
asking as well, although nearly all of the disk space is in the slots. `--slots-only` separates the two. Plain
`prune` still does both, because projects on 0.12 know it that way. Someone who forgets the option can therefore
delete reports, so the texts for agents give the command with it.

### A slot that is leased meanwhile stays

A slot is removed with Git's single `--force`, which removes a modified checkout and
refuses a locked one. A take waits for its turn, per `design@worktree-pool@one-command-at-a-time`. One that works
without the lock can still lease the slot between the check and the removal, and the removal then fails. The build, the private Git directory and the commits
only its HEAD reached go with the slot.

If a directory in the slot cannot be deleted, Git forgets the slot all the
same, per `grounding@version-control@worktree-records`. `prune` then says what is left to delete by hand. It asks
Git whether the slot is forgotten, because a `.git` file can be left in the directory too.

### One thing it cannot remove stops nothing

`prune` and `release` work through several slots and takes. Once they have begun, they go on after a failure and name it.
If `prune` stopped at a directory it cannot delete, each later run would stop there too, and what comes after it would never go.
The slots of a `release` do not depend on one another.

Both used to stop at the failure and print only the error. In December 2026 a reviewer pruned with a read-only directory in an old
scratch directory, and was not told which slots were already gone. Nothing brings those back, and `list` shows only what is left. For
`release` we knew it from the code alone.

- A slot that is left is a `skipped` line on standard output. Every other failure goes to standard error.
- A `prune` with a failure exits 1 even if it removed nothing else, since part of a directory can be gone. A `release` that
  ended no lease has changed nothing and exits 2, per `design@cli@exit-code-ladder`.
- After a scratch directory that cannot be deleted whole, the record of its take stays, so a later `prune` tries again.
- If `release` cannot record its time, the lease still ends. `prune` may then count the age from the take and delete the
  scratch directories too early. On a full disk the record can be left empty, and `prune` then leaves them for good. The message says both.
