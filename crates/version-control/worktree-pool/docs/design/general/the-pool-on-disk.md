# The pool on disk

## A slot outlives its lease, with its build, so its next take builds incrementally `subject:slot-persistence`

Several reviewers may need independent builds of the same revision.
A fresh checkout per reviewer isolates edits, but repeating the review
means paying for every clean build again. The owner identified memory
pressure as a reason for keeping slots even where waiting for builds
would be acceptable. A slowdown costs time. Exhausting memory can
interrupt every session on the machine.

### Three costs that call for different precautions

| Cost | What helps | What remains |
| --- | --- | --- |
| Recompilation | Reuse a fixed checkout and its target directory. Cargo can reuse compatible outputs. | A new slot or a change to a common dependency can still require a large build. |
| Peak memory in live processes | Stagger expensive preparation or limit concurrent compilation. See `design@worktree-pool@build-jobs-bound`. | A job count based on CPUs cannot guarantee enough memory for compilation, linking and other applications together. |
| Storage of build products | Keep the pool on disk with the principal checkout. | On a RAM-backed temporary filesystem even a finished build can compete for memory and swap until its files are removed. Check where the checkout and any redirected outputs actually live. |

### What happened on shared machines

The issue `the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md`
in the root open issues directory recorded separate incidents. Read it
in the parent of the commit titled “The spec of permanent worktree slots:
`klarch worktree` keeps a pool of detached worktrees per clone”.

- On 7 November 2026 eleven reviewers built on a shared tmpfs. With
  0.7 to 2.3 GB per reviewer it reached its quota. Three builds failed.
- On 16 November eleven concurrent builds were interrupted when the
  machine ran out of memory and restarted. Other processes were running
  too. That session does not establish a safe number of concurrent jobs.
- On 25 November a different session left 32 GB of builds in scratch.

These observations illustrate the separate risks. They do not predict
what a particular project will need. Reuse trades persistent disk space for fewer repeated builds.
A shared target directory would make reviewers wait on one build lock
and switching checkouts would invalidate checkout-specific products.

### Keep the cache while relinquishing the work

A slot is a linked worktree with recorded pool state. A failing
`post-checkout` hook can leave a worktree without that state. Its
presence alone establishes neither a slot nor a lease.

Release ends the lease and leaves the checkout, its target directory
and the take's scratch directories in place. The next take can discard
the work under `design@worktree-pool@release-relinquishes-the-slot`,
detach at a different commit and build over the cached target at the
same path. Use prune to reclaim disk space.

A test that must escape the principal checkout's Cargo configuration
needs a worktree outside it. See `design@worktree-pool@pool-location`.
Choose disk-backed storage there too.

- `relies-on` `design@knowledge-architect@a-build-is-tied-to-its-checkout`

## One pool per clone, with working files in the principal checkout `subject:pool-location`

The Git library supplies the principal checkout from the worktree registry and the
common Git directory, `<common>`. Every caller in the clone uses the same two roots,
including a session already working in a linked checkout. Use `<pool>` for
`path@agent-config@worktrees/` at the principal checkout's root.

| Purpose | Path |
| --- | --- |
| Detached worktree | `<pool>/slots/<n>` |
| Session on a branch | `<pool>/features/<name>` |
| Agent's working files | `<pool>/scratch/<take id>/<agent>` |
| Slot state | `<common>/klarch/slots/<n>` |
| Take record | `<common>/klarch/takes/<take id>` |

Deriving the first three paths from the caller's directory would split the pool.
Two agents could then lease different slots with the same number against one state
file. A failed lookup stops the operation, per `design@git@failed-git-is-an-error`.

Allocation requires the exact line /.knowledge-architect/worktrees/ in the
principal checkout's `.gitignore` and effective coverage by the ignore files.
Refuse tracked files under the pool and check coverage before creating working
directories. Even a caller without a project manifest must protect the checkout
from untracked worktrees and reports. The project check and `init` require the same
rule locally. For a project in a subdirectory, a line there alone cannot protect
the checkout root.

The common directory would save an ignore rule, but a harness can require permission
for edits under Git metadata. The owner accepted the ignore rule to keep ordinary
edits outside that boundary. Creating a worktree and locking it still write Git
metadata. A directory under `target/` would let `cargo clean` delete reports and
leave registered slots without working files. An external cache can sit outside
the harness's permitted working directories.

Keep registered slots and features under `<common>/klarch/worktrees/` and
`<common>/klarch/features/` at their actual paths. Discover old takes at
`<common>/klarch/scratch/`. Moving a live directory would strand its holder.
Check both layouts for conflicting identities before allocation. Reserve each
new name with a regular file in its old location. Keep these small records across
reuse. An older binary requires an exclusive directory there. Only act on a current
slot or scratch directory with the corresponding reservation. A detached checkout
alone could belong to someone else. A legacy record can outlive its old scratch.
A number reservation survives removal of a worktree. Require a second marker,
`klarch-slot-<n>`, in the linked worktree's own Git directory before resetting
or pruning a current slot. Git removes this marker with the registration.
Without it, a checkout recreated at the same path could lose everything it holds,
since a take discards a released slot's contents, per
`design@worktree-pool@take-resets-slot`. For a legacy slot, require readable slot state before reuse. Check
the principal index before pruning too, even if the ignore rule has gone away. Allow release without a scratch check so the holder can relinquish
the lease without deleting anything.

Use the current binary for listing and cleanup. An older prune can encounter
a reservation file where it expects a scratch directory and fail. A lease belongs
to the registered worktree, per `design@worktree-pool@slot-lease`.

Cargo reads configuration files above the slot, including those of the principal
checkout. If the commit in a slot omits a key, the checkout's configuration can
supply it. Reproduce a claim that depends on Cargo configuration in a separate
temporary repository outside those parent directories, or state the limit.
The adversarial reviewer receives this instruction because scratch also lies
under the principal checkout. Cargo also looks for
a workspace in the parent directories. The project supplies its own manifest in a
slot or feature worktree. Each agent's scratch directory gets its own workspace, per
`design@worktree-pool@scratch-holds-a-workspace-of-its-own`.

- `relies-on` `design@git@failed-git-is-an-error`
- `relies-on` `design@worktree-pool@slot-lease`

## A repository inside a project does not reach the project's pool `subject:the-pool-is-the-repository-s-own`

An agent makes a trial repository in its scratch directory and runs a pool command there. The
search for a manifest goes upwards, past the trial, and finds the project around it. In a trial,
`worktree prune --unused-for 0` then deleted the outer project's released reports. The person who typed
it meant a repository made to be thrown away.

### Compare the two repositories before any verb runs

`cli` asks Git for the common directory of the working directory and of the project it found.
Where they differ it refuses and names both. A slot or a feature worktree shares that directory with
the principal checkout. It keeps its pool even at a commit from before the project had a manifest,
where the search goes past it. A submodule without a manifest is refused.

`design@cli@a-manifest-above-the-work-tree-is-another-repository-s` answers a similar
question for `history` and compares top levels. `history` works on the branch of one worktree, and
the pool belongs to all of them.

A scratch directory without a repository of its own still belongs to the principal checkout.
`issue@worktree-pool@git-in-scratch-reaches-the-principal-checkout` covers that.

## Slots are numbered, and the pool grows only when no slot is free `subject:slot-naming`

A slot is numbered from 1 and names no agent or axis. A take reuses a free eligible
slot before allocating another. For a new slot, reserve the number by exclusively
creating a regular file at `<common>/klarch/worktrees/<n>`. An older binary needs
to create a directory there, so it cannot allocate the same number concurrently.
Keep the reservation across reuse. Create the new slot directory exclusively
as well, since `git worktree add` accepts an existing empty directory. A reservation
alone grants no authority to reuse or remove a directory.

On the Windows runner an exclusive file creation over an old scratch
directory returned access denied. Treat that error as a name in use only
when inspection confirms an ordinary directory at the legacy path.
Skipping every denial could retry indefinitely under a read-only parent.

Only a registered detached worktree at the exact numbered path can be reused.
A directory can belong to another project, and the marker file can point to
another slot of the same clone. Verify the common directory and the return
link from Git's administrative directory. Refuse redirected roots and state files
before writing. An unregistered directory still occupies its number.

A pool handle can outlive a take made in another checkout. Read the registry
again when checking leases after reading the take record. Otherwise a prune
of age zero can see the new record, miss the lease and delete active scratch.
The listing can share the lease observations it prints across all its rows.

The nearest rival names slots by axis, such as `adversarial-1`: two sessions then compete for one
name, and every name ever used keeps a warm `target/` of its own.

## A kind word prefers a free slot whose last take had it, and partitions nothing `subject:kind-is-a-preference`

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
class words are each project's own, so workflow guidance cannot name them. And a partition makes a
cold slot while slots of the other class are free, where cargo shares the dependencies' artifacts
between a partial build and a whole one, so a slot used for both stays warm for both. The cost: a
slot that ran one whole build uses a whole build's disk.

- `relies-on` `design@git@lease-file-owner`
