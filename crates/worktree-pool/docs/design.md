# Design

How worktree-pool is built, and why. Each level-three heading is one decision with its standing
argument. What the Component is for is `design@knowledge-architect@pool-component`.

## The pool on disk

### A slot outlives its lease, with its build, so its next take builds incrementally `##slot-persistence`

A slot is a linked worktree that no verb but `prune` removes: `release` ends its lease and leaves
the slot, its `target/` and the scratch directories of its take. The next take of the slot, at
another commit, detaches it there and builds over the target directory the earlier lease left, so
cargo recompiles what the change reaches, and every slot path stays fixed, which keeps the value
`design@knowledge-architect@a-build-is-tied-to-its-checkout` ties a build to constant for the slot.
It serves `goal@tasks-a-tool-does-better-are-the-tool-s`, by which a tool makes and reuses the
worktrees of a batch of agents.

The nearest rival, a worktree made at each review and removed at its end, builds cold for every
agent of every review, 0.7 to 2.3 GB of build output each in the instances the issue that recorded
the review's worktrees counted, in the sessions of 2026-10-31 to 2026-11-25, and spends the same
disk at the peak of a review as a pool does, since every agent of a batch holds a worktree while it
runs: `rejected@worktree-pool@worktree-made-and-removed-per-review`. One target directory shared by
every worktree, in place of a slot's own, costs a rebuild at each switch between checkouts and a
wait on the build lock, where every target is tied to its checkout.

**Relies on:**

- `design@knowledge-architect@a-build-is-tied-to-its-checkout`

### The pool sits under git's common directory `##pool-location`

Slots are `<common>/klarch/worktrees/<n>`, the scratch directories `<common>/klarch/scratch/`, and
the pool's own state `<common>/klarch/slots/` and `<common>/klarch/takes/`, `<common>` being the
directory `common_dir` of the `git` library answers, from the main worktree or a linked one alike.
`common_dir` fails with git's reason where git cannot say, per `design@git@failed-git-is-an-error`,
since a pool made elsewhere is a write in the wrong place. git walks no file of its common
directory, so the checker's walk never meets a slot, no ignore rule and no rule of the checker are
needed, and `cargo clean` does not reach the pool. Measured with git in a scratch repository and in
this repository: a slot under `.git/klarch/` is an ordinary worktree, `rev-parse --show-toplevel`
gives the slot and `--is-inside-git-dir` gives `false`; `git gc`, `git worktree prune` and
`git fsck` leave the slot and its record; cargo builds inside it; the main checkout's `git status`
stays empty, which the test `a_detached_worktree_under_the_common_directory_leaves_the_main_status_empty`
of `path@git@src/worktree.rs` holds; and an agent the harness dispatches is allowed its Bash, Edit
and Read tools there.

The nearest rival, `.klarch/worktrees/` in the project's tree, needs an ignore rule and a rule of
the checker requiring it: `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule`.
`target/klarch-worktrees/` is deleted by `cargo clean`, which leaves git's records of the slots
stale until `git worktree prune`; a user cache directory outside the project lies outside the
harness's working directory, where the harness may ask for a permission at each action of an agent.

**Relies on:**

- `design@git@failed-git-is-an-error`

### Slots are numbered, and the pool grows only when no slot is free `##slot-naming`

A slot is `<n>`, a number from 1, and names no agent and no axis. A take leases a free slot for each
agent, and makes a new slot, the next number, only where none is free, so the pool's size is the
peak number of agents leased at once. A new slot's directory is created exclusively before
`git worktree add` fills it, since git accepts an existing empty directory, so two takes that pick
one number at once never add two worktrees at one path: the loser moves to the next number.

The nearest rival names slots by axis, such as `adversarial-1`: two sessions then compete for one
name, and every name ever used keeps a warm `target/` of its own:
`rejected@worktree-pool@slots-named-by-axis`.

### A kind word prefers a free slot whose last take had it, and partitions nothing `##kind-is-a-preference`

An agent's entry of a take is `<name>` or `<name>=<kind>`, read by `parse_agent`. A take prefers,
for an entry with a kind, a free slot whose last take had that kind, read from the slot's state, and
otherwise takes any free slot. It leases the entries with a kind before those without, since an
entry without a kind takes the lowest free slot, which can be the one a later entry's kind
prefers. The slot state is the pool's own file per slot, `<common>/klarch/slots/<n>`,
a JSON object holding the slot's last take id, its last kind and the times of its last take and its
last release; a take writes it, and a release updates it with the time. The state is a file of the
pool's, not the directory's modification time, which every write inside the slot changes and which
differs between systems, nor the lease file, which a release removes, nor a file in git's
administrative directory of the slot, which puts the pool's state in git's layout, against
`design@git@lease-file-owner`.

The nearest rival, fixed classes of slot such as whole and partial builds, loses on two facts. The
class words are each project's own, so the installed text cannot name them. And a partition makes a
cold slot while slots of the other class are free, where cargo shares the dependencies' artifacts
between a partial build and a whole one, so a slot used for both stays warm for both. The cost: a
slot that ran one whole build uses a whole build's disk.

## Leases

### A lease is git's own lock file, created exclusively, and a release ends the leases of the take it names `##slot-lease`

A take leases a slot with `lock_worktree` of the `git` library, an exclusive create of the slot's
`locked` file, per `design@git@lease-file-owner`, holding three lines: the take id, the agent's
name and the time. Every slot is leased so, a slot the take just made included, and a take whose
create fails, because another take leased the slot first, moves to the next slot. git reads the
file as the worktree's lock, so `git worktree remove` refuses a leased slot unless `--force` is
given twice, and `git worktree prune` keeps its record.

`release <take id> [<slot>...]` removes each lease that holds that take id, or, given slots, the
leases of the named slots, and refuses a named slot whose lease holds another take id, judging
every named slot before it removes the first lease, so a refusal writes nothing. It reads a lease's
take id through `worktree_lock_holder`, so the pool never names git's lock file. It exits 1 where it
ended no lease, per `principle@exit-code-ladder`. A release named by slot alone could not tell its
own take's lease from another's.

The nearest rival, `git worktree lock`, checks and then writes, so two sessions can both pass its
check and lease one slot, after which each take resets it under the other.

**Relies on:**

- `design@git@lease-file-owner`

### No timeout frees a lease: a take skips a held slot and reports a lease older than 24 hours with its holder `##no-timeout-frees-a-lease`

A lease left by a session that ended without its release is never taken by a timeout. A take skips
it and takes or makes another slot, `list` shows it with its holder and its age, and a take prints
on stderr each lease of the pool older than 24 hours, with its holder, aged by the time the holder's
text holds. `release --force <slot>...` ends the named slots' leases whatever take holds them; it is
run by the owner or on the owner's word, per `goal@the-owner-decides`, since the holder may still
run and the next take resets the slot under it, which cannot be undone, and
`design@agent-skills@pool-deletions-are-the-owner-s` keeps it out of every instruction of the
installed text.

24 hours is longer than any review or audit pass the issue that recorded the review's worktrees
described, each held within one session, so a lease printed is one no running batch holds; a bound
of one working day, 8 hours, is passed by a long audit pass while its leases are live.

The nearest rival, a lease stolen after a timeout, takes a slow agent's live lease, and the next
take resets the slot under it; a stale lease costs one slot's disk, which `list` and the warning
show.

## Taking a slot

### A take skips a slot with tracked changes, a mutation record or a HEAD no ref reaches, detaches the others at its commit, and deletes their untracked files no ignore rule covers `##take-resets-slot`

A take checks its arguments and `GIT_INDEX_FILE`, resolves `--at` to one commit with `commit_of`,
and asks the ignore question of `design@worktree-pool@clean-under-the-pin` in the worktree it runs
in, each before any write. Then, for each slot it leases, in this order: where the slot's tracked
files differ from its HEAD, its git directory holds a mutation record, or no ref of the repository
reaches its HEAD, the take removes its lease, skips the slot, reports it on stderr, and takes or
makes another; otherwise it detaches the slot at the commit, asks the ignore question again in the
slot, and runs `git clean -fd` there, through the `git` library, under the per-user ignore file
pinned away. The clean deletes no ignored path, `target/` among them, so the clean never needs the
target directory's name, which `build.target-dir` can change; an ignored file whose path the commit
taken tracks is written over by the detach, since `git checkout` treats an ignored file as one it
may overwrite.

A mutation record is the path `git rev-parse --git-path knowledge-architect-mutate` names in the
slot, `MUTATE_RECORD` of `path@worktree-pool@src/lib.rs`: a run killed between its mutation and
its restore leaves there the only copy of the pre-image, per
`design@mutate@record-lives-in-the-git-directory`, and the reset would run over the mutant. A
tracked change is work no commit holds. A HEAD no ref reaches, asked with
`head_is_reached_by_a_ref` of the `git` library, is a commit made in the slot, which the detach
leaves to the slot's reflog alone and the removal of the slot drops, after which `git gc` can
delete it; a slot taken at a commit no ref reaches is skipped so too, until a ref reaches it. None
is a byte of the kind the clean may delete, the bytes of a slot outside the commit it was taken at,
written under an earlier lease, which `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
counts as no byte the project wrote; the clean deletes those alone.

The nearest rival, `git clean -fdx -e target`, deletes ignored build inputs, and must read Cargo's
configuration for the target directory's name.

**Relies on:**

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
- `design@mutate@record-lives-in-the-git-directory`

### A take refuses a slot whose `target/` the project's ignore rules, or the clone's exclude file, do not ignore `##clean-under-the-pin`

Every git invocation of the library runs with the per-user ignore file pinned away, per
`design@git@per-user-ignore-file-pinned`, so under the clean a `target/` that only a user's global
excludes file ignores counts as untracked and not ignored, and the clean would delete its build at
each take. A take therefore asks, with `ignores` of the library, whether `target/`, spelled with its
trailing slash, is ignored by the rules that count under the pin: the project's ignore files and the
clone's `.git/info/exclude`. The slash is needed since git matches a directory rule against a
spelling with no slash only where the directory exists, per
`issue@model@an-ignored-path-with-no-slash-passes-by-build-state`, and a new slot holds no
`target/` yet. Where it is not ignored, the take refuses and names the rule to add: `/target/` in
the project's `.gitignore`, the line `cargo new` writes as `/target`, or in `.git/info/exclude`.

It asks twice: before any write, in the worktree it runs in, so the common refusal writes nothing;
and in each slot after the detach and before the clean, since the rules that count are those of the
commit taken, so a refusal there deletes nothing and removes the take's leases. For a project that
lies in a subdirectory of its repository, the `target/` asked of, and printed, is the one under the
project's directory, at the same path from the top in each slot, since that is where the project's
build writes, and the rule named goes in that directory's `.gitignore`.

**This is an ask of a target project**, per `principle@ask-by-reliance`: the take relies on it, and
knowledge-architect ships no other mode that serves its absence, so this head states the ask and
holds it on this argument, the setup skill lists it, per
`design@agent-skills@asks-stated-in-installed-text`, and the crate's README states it. **The take's
refusal holds the ask, not a rule of the checker**, a departure from
`principle@ask-checked-where-cheaper`: the take asks the question mechanically, under the rules
that count, at each use and before any write, and names the rule to add, so the one tool that relies
on the ask checks it where it relies on it, and a project that never takes a slot meets no finding.
The checker does not check it, so a Migration entry names it, per
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`.

The nearest rival, a clean past the library that honours the global excludes file, is a new
instance of `issue@git@tools-run-git-past-the-wrapper`.

**Relies on:**

- `design@git@per-user-ignore-file-pinned`
- `principle@ask-by-reliance`
- `principle@ask-checked-where-cheaper`

### A take prints a build job count per slot: the machine's parallelism divided by the number of agents, at least 1 `##build-jobs-bound`

For a take of N agents, a take prints for each slot a job count, the machine's available
parallelism divided by N, at least 1, which the dispatch hands each agent as `CARGO_BUILD_JOBS`.
Slots that persist make the count less needed and not unneeded: a new slot's first build, or a
change to a crate every other crate depends on, rebuilds most of the project in every slot of the
take at once.

The nearest rival prints no count and leaves each build at Cargo's default. In the instance the
issue that recorded the review's worktrees counted, eleven cold builds at Cargo's default job count
ran a machine of 30 GB of memory and 32 cores out of memory, and finished after a restart with
`CARGO_BUILD_JOBS=3` each; the owner's other processes ran during the first attempt and were stopped
before the second, so the count alone is not shown to have prevented the failure.

## Scratch directories

### A take makes one scratch directory per agent, named by the agent under the take's id `##scratch-per-agent-of-a-take`

One take is one batch, such as one review. A take makes its take id, the UTC time of the take as
`YYYYMMDD-HHMMSS`, by an exclusive create of `<common>/klarch/scratch/<take id>/`, adding `-2`,
`-3` and so on where that exists, as for two takes in one second, and creates
`<common>/klarch/scratch/<take id>/<agent>/` for each agent it names, empty. It refuses an agent
name given twice, and a name or a kind outside ASCII letters, digits, `-` and `_`, with exit 2,
writing nothing, so each is a directory name on every system the tools run on, and never `..`. The
take id reads in order in `list` and by eye; an id the caller passes costs the dispatcher a choice
and a refusal on a collision, and a counter tells nothing. The take's record,
`<common>/klarch/takes/<take id>`, a JSON object, holds its time, its agents and slots, and the
time its last lease ended, by a release or by the take itself where it failed after its first
write.

The scratch directories sit outside every slot, so the clean of a slot never reaches them. Naming
the scratch by the agent within a take tells whose report a directory holds with slots that stay
anonymous; the rival that names the slot by its agent for that keeps the costs of
`rejected@worktree-pool@slots-named-by-axis`.

### No verb but `prune` deletes a scratch directory `##take-deletes-no-scratch`

A take creates scratch directories and deletes none, of any take; a release leaves them. When a
saved workflow runs a batch, its reports are in no session's transcript, so the scratch file is
their only copy, per
`issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript`, and the next take
of a slot can come from another session at any time after the release. The nearest rival, a slot's
scratch emptied by its next take, deletes that copy.

### A take makes the scratch directories under the pool and prints them, and its caller names no path `##scratch-in-command`

A take creates every scratch directory of its batch under `<common>/klarch/scratch/` and prints
each beside its slot, so the caller chooses and passes no path, and every take's reports sit in one
place, where they are found later. The nearest rival, a root the caller names, `take --scratch
<root>`, costs the dispatcher a path to choose at each batch and spreads the reports over as many
places as callers chose.

## Pruning

### `list` shows each slot and each take, and `prune` removes the free slots and the take directories unused for an age its caller states `##slot-pruning`

`list` shows each slot's lease, holder and age, its last take, its last kind, its last use and the
size of its `target/`, and each take directory with its age. `prune --unused-for <days>` removes,
through the `git` library, each free slot whose last use, the later of the two times of its state,
is older, by `git worktree remove` without `--force`, then `git worktree prune`; and each take
directory with its record whose take ended its last lease that long ago, aged by the take's record,
not the directory's modification time. It never removes a leased slot, nor a take directory whose
take still holds a lease. It skips a free slot whose tracked files differ from its HEAD, whose git
directory holds a mutation record, or whose HEAD no ref reaches, as a take does, per
`design@worktree-pool@take-resets-slot`, and reports it, exiting 1, so `git worktree remove`
deletes no only copy of a pre-image or of a commit; git itself
refuses a slot that holds an untracked file no ignore rule covers.

Nothing runs automatically: a stale slot costs disk alone, which `list` shows, and a command needs
no scheduler. `prune` deletes take directories that can hold a report's only copy, which cannot be
undone, so it is run by the owner or on the owner's word, per `goal@the-owner-decides`, and
`--unused-for` takes no default: the one who runs it states the age, where a default such as 14
days lets a run with no age delete reports no one chose to delete.
`design@agent-skills@pool-deletions-are-the-owner-s` keeps it out of every instruction of the
installed text.
