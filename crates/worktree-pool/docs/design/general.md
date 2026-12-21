# Design

How worktree-pool is built, and why. Each level-three heading is one decision with its standing
argument. What the Component is for is `design@knowledge-architect@pool-component`.

## Dependencies `group:dependencies`

### The pool depends on no crate of the workspace but `git` `##pool-depends-on-git-alone`

The pool needs nothing of the workspace's crates but `git`: it takes no decision about a project's
documents, so it reads no manifest, no model and no check, and of `check` it would use the writer to
stdout alone, one function with its test. The rival, a dependency on `check` for that writer, builds
the checker into every build and every test of the pool, `model`, `cargo-reader`, `methodology` and
`toml` among its dependencies, so a race of two takes or a lease's age is no longer judged with none
of the checker built, and every change of the checks rebuilds the pool's tests, to save one function
and its test. `design@query@query-depends-on-no-check` keeps `query` off the checks on a ground of
the same kind: each of the checks can change with no change there.

## The pool on disk `group:the-pool-on-disk`

### A slot outlives its lease, with its build, so its next take builds incrementally `##slot-persistence`

A slot is a linked worktree that no verb but `prune` removes: `release` ends its lease and leaves
the slot, its `target/` and the scratch directories of its take. The release relinquishes every
other byte of the slot, per `design@worktree-pool@release-relinquishes-the-slot`, and the slot keeps
its assigned target directory as a cache alone. A slot exists once git has added
its worktree and the take has written its state: a worktree git made before it failed, as a
`post-checkout` hook that fails makes it, holds no state, no lease and no build, and is no slot. The next take of the slot, at
another commit, detaches it there and builds over the target directory the earlier lease left, so
cargo recompiles what the change reaches, and every slot path stays fixed, which keeps the value
`design@knowledge-architect@a-build-is-tied-to-its-checkout` ties a build to constant for the slot.
It serves `principle@tools-and-judgement`, by which a tool makes and reuses the
worktrees of a batch of agents.

The nearest rival, a worktree made at each review and removed at its end, builds cold for every
agent of every review: the issue that recorded the review's worktrees, `path@elsewhere@docs/open-issues/the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md`, which the commit "[plans, knowledge-architect, agent-skills] The spec of permanent worktree slots: `klarch worktree` keeps a pool of detached worktrees per clone" deleted, on main, counted 0.7 to 2.3 GB of build output per reviewer in one of its ten
sessions, from 2026-10-31 to 2026-11-25, and 32 GB of builds left in one session's scratch
directory. It spends the same disk at the peak of a review as a pool does, since every agent of a
batch holds a worktree while it runs. A test whose result depends on the Cargo configuration still
takes a worktree made for it outside the principal checkout, since a slot inherits that
configuration and gives it a wrong result, per session guidance and
`design@worktree-pool@pool-location`: for that class, the cold build is the lesser cost. One target
directory shared by
every worktree, in place of a slot's own, costs a rebuild at each switch between checkouts and a
wait on the build lock, where every target is tied to its checkout.

**Relies on:**

- `design@knowledge-architect@a-build-is-tied-to-its-checkout`

### One pool per clone, with working files in the principal checkout `##pool-location`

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

**Relies on:**

- `design@git@failed-git-is-an-error`
- `design@worktree-pool@slot-lease`

### Slots are numbered, and the pool grows only when no slot is free `##slot-naming`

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
class words are each project's own, so workflow guidance cannot name them. And a partition makes a
cold slot while slots of the other class are free, where cargo shares the dependencies' artifacts
between a partial build and a whole one, so a slot used for both stays warm for both. The cost: a
slot that ran one whole build uses a whole build's disk.

**Relies on:**

- `design@git@lease-file-owner`

## Leases `group:leases`

### A lease is git's own lock file, created exclusively `##slot-lease`

A take leases a slot with `lock_worktree` of the `git` library, an exclusive create of the slot's
`locked` file, per `design@git@lease-file-owner`, holding three lines: the take id, the agent's
name and the time. Every slot is leased so, a slot the take just made included, and a take whose
create fails, because another take leased the slot first, moves to the next slot. git reads the
file as the worktree's lock, so `git worktree remove` refuses a leased slot unless `--force` is
given twice, and `git worktree prune` keeps its record.

The lease is exclusive, since the create is, per `design@git@lease-file-owner`, so two takes never
lease one slot, after which each would reset it under the other.

**Relies on:**

- `design@git@lease-file-owner`

### A release names the take whose leases it ends `##release-names-its-take`

`release <take id> [<slot>...]` removes each lease that holds that take id, or, given slots, the
leases of the named slots, and refuses a named slot whose lease holds another take id, judging
every named slot before it removes the first lease, so a refusal writes nothing. It reads a lease's
take id through `worktree_lock_holder`, so the pool never names git's lock file. It exits 1 where it
ended no lease, per `design@cli@exit-code-ladder`.

The nearest rival, a release named by slot alone, could not tell its own take's lease from
another's. The take id given as an option, `--take <take id>`, adds one word to every release that
names its take.

### A release relinquishes everything the slot holds, and its holder keeps what matters elsewhere first `##release-relinquishes-the-slot`

A slot is a disposable experimental checkout. Its release, by its holder, by a
dispatcher or forced on the owner's word, relinquishes the slot's contents:

| Relinquished at release | Kept by the pool |
| --- | --- |
| Tracked edits, staged content and entries hidden by `assume-unchanged` or `skip-worktree` | The checkout itself, reset by the next take |
| Commits made on the slot's detached HEAD | The assigned target directory, as a cache only |
| The record of a mutation run in the slot's private Git directory | Every ref, branch and the shared object store |
| Untracked and ignored files, nested repositories included | The take's scratch directories, per `design@worktree-pool@take-deletes-no-scratch` |

The rule holds for every slot, those made before it included, whether a managed
dispatch or a manual `take` leased it. No age substitutes for a release, per
`design@worktree-pool@no-timeout-frees-a-lease`, and no location does either: only
a verified pool slot that no lease holds is reclaimed, per
`design@worktree-pool@take-resets-slot`. A holder keeps its findings in its report
or in its take's scratch before it returns. Durable work belongs on a branch, in a
feature worktree, per `design@worktree-pool@feature-worktree-verb`. A transcript
can help rebuild a file an agent wrote, but it cannot guarantee a result that
depended on external inputs or a nondeterministic command, so the release is the
boundary, not a recovery path. What the release relinquishes is the third kind of
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`: no byte the project wrote.

The owner chose this contract for managed and manual slots alike and applied it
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

**Relies on:**

- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `design@worktree-pool@no-timeout-frees-a-lease`

### No timeout frees a lease: a take skips a held slot and reports a lease older than 24 hours with its holder `##no-timeout-frees-a-lease`

A lease left by a session that ended without its release is never taken by a timeout. A take skips
it and takes or makes another slot, `list` shows it with its holder and its age, and a take prints
on stderr each lease of the pool older than 24 hours, with its holder, aged by the time the holder's
text holds. `release --force <slot>...` ends the named slots' leases whatever take holds them; it is
run by the owner or on the owner's word, per `goal@owner-direction-and-authority`, since the holder may still
run and the next take discards the slot's contents under it, which cannot be undone.

24 hours is longer than any review or audit pass the issue named in
`design@worktree-pool@slot-persistence` described, each held within one session, so a lease printed is one no running batch holds; a bound
of one working day, 8 hours, is passed by a long audit pass while its leases are live.

The nearest rival, a lease stolen after a timeout, takes a slow agent's live lease, and the next
take discards the slot's contents under it; a stale lease costs one slot's disk, which `list` and the warning
show.

## Taking a slot `group:taking-a-slot`

### A take reclaims a released slot whole, once it has established that the pool owns it and no one uses it `##take-resets-slot`

A take checks its arguments and `GIT_INDEX_FILE`, resolves `--at` to one commit with `commit_of`,
and asks the ignore question of `design@worktree-pool@clean-under-the-pin` in the worktree it runs
in, each before any write. Then it takes three steps in order for each slot it leases. A slot that
fails any of them is never returned: the take removes its lease, reports the slot on stderr and
takes or makes another.

1. **Identity and exclusive use.** The slot is a registered detached worktree at its exact
   numbered path, with the reservation and the `klarch-slot-<n>` marker of
   `design@worktree-pool@pool-location`, or, for a legacy slot, readable slot state. Its common
   directory and the return link of its private Git directory agree, and neither its root, its
   private Git directory nor its state files are redirected. The take holds the slot's lease, per
   `design@worktree-pool@slot-lease`. Missing or unreadable ownership or lease information, an
   ambiguous identity, a slot attached to a branch and a competing lease each refuse the slot.
   `verify_slot` of `path@worktree-pool@src/unrecorded.rs` asks these questions.
2. **Private Git state.** Before the checkout, `slot_admin` of the `git` library reads the slot's
   private Git directory. It refuses an unfinished Git operation, a sparse checkout, and
   per-worktree configuration, any of which could change the next assignment. A Git lock, such as
   an index lock, refuses the slot: no step forces past one. These checks guard the next
   assignment and stay separate from the deliberate discard of the third step, which they never
   widen. The assigned target directory is checked too, per
   `design@worktree-pool@clean-keeps-ignored-paths`.
3. **Discard and reset.** The take removes the slot's mutation record, the path
   `git rev-parse --git-path knowledge-architect-mutate` names in the slot, `MUTATE_RECORD` of
   `path@worktree-pool@src/lib.rs`, after checking that the path lies in the slot's registered
   private Git directory, per `design@mutate@record-lives-in-the-git-directory`. The removal follows
   no link. It then resets the slot with `reset_detached_slot` of the `git` library, per
   `design@git@slot-operations`, which resets the index's hidden entries, those marked
   `assume-unchanged` or `skip-worktree`, and checks the commit out detached with force, so the
   index and every tracked file match the commit.

A checkout runs the `post-checkout` hook, which can change the index, the files or the private Git
state, so the take checks the result before it hands the slot on: the identity and private state of
the first two steps again, the lease still its own, no mutation record, a detached HEAD at exactly
the requested commit, no hidden index entry and tracked files equal to HEAD. A hook can move HEAD,
or attach the slot to a branch at the same commit, which would leave the slot outside the detached
pool's inventory and could send later commits to the wrong branch, so the symbolic target is
checked as well as the commit. The take then asks the ignore question again in the slot and runs
the clean of `design@worktree-pool@take-deletes-unignored-untracked-files`, which removes whatever
untracked file the hook left and checks that only the target directory remains. An error in any
check fails closed: the slot is skipped as above, and a later take reclaims it again.

A slot the take makes is added detached at the take's commit and holds nothing of an earlier lease,
but its checkout hook has run, so the same clean and verification follow. A worktree git added
before failing holds no slot state, and no release relinquished it. The take removes it only while
its index hides no entry, its tracked files match the commit and its HEAD is the requested commit,
detached; otherwise it keeps the worktree and reports it, since the failing hook itself can have
hidden an edit or moved HEAD to an unrecorded commit.

The third step discards what `design@worktree-pool@release-relinquishes-the-slot` lists: tracked
and staged edits, hidden entries, a mutation record, and commits that only the slot's HEAD reached,
whose objects git may keep for a while after. It moves only the slot's own HEAD, and touches no
branch or other shared ref, no other worktree and no scratch directory. The retained target directory may hold a mutant's build, per
`issue@mutate@the-target-directory-holds-the-last-mutant-s-build-after-a-run`, so a binary is
evidence for a new lease only once Cargo has rebuilt it there. The Git operations are the
library's, per `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`; the choice to apply them
to a slot, and every check before it, are the pool's.

The nearest rival keeps the earlier policy, a skip of every slot whose index hides entries, whose
tracked files differ from HEAD, or that holds a mutation record or a commit no ref reaches past its
last take's commit. It loses to the release contract, per
`design@worktree-pool@release-relinquishes-the-slot`. A rival that reclaims a directory by its age
or its location loses too: neither establishes that the pool owns it or that no one uses it.

**Relies on:**

- `design@worktree-pool@release-relinquishes-the-slot`
- `design@worktree-pool@slot-lease`
- `design@mutate@record-lives-in-the-git-directory`
- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

### A take deletes, in each slot it reclaims, every untracked and ignored path but the slot's assigned target directory `##take-deletes-unignored-untracked-files`

After the reset and the second ignore question, a take runs `clean_slot` of the `git` library in
the slot: `git clean -ffdx` over the whole worktree, with the assigned target directory as its one
exclusion, per `design@worktree-pool@clean-keeps-ignored-paths`. `-x` reaches ignored files and the
second `-f` reaches nested repositories, so no experiment's output survives to the next lease. The
clean keeps the library's protections: the per-user ignore file pinned away, per
`design@git@per-user-ignore-file-pinned`, and the variables that change how git reads a pathspec
removed for it. The library then lists what remains untracked or ignored, and the take refuses the
slot where anything but the target directory is left, per `design@worktree-pool@take-resets-slot`.

The bytes it deletes are those a release relinquished, per
`design@worktree-pool@release-relinquishes-the-slot`, which
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote` counts as no byte the project wrote: a
slot is a directory the pool keeps for its own reuse across takes, apart from the project's
working copy, and the next take resets it. The project's work stays out of it by contract. Durable
work is done on a branch in a feature worktree, per session guidance, and an agent keeps its
findings in its report or in its scratch directory, which sits outside every slot and which `take`
never deletes, per `design@worktree-pool@take-deletes-no-scratch`.

The rival that keeps every ignored path, `git clean -fd` alone, carries an experiment's ignored
files, a local configuration file or an ignored output among them, into the next and independent
investigation in that slot. The rival that recreates each slot keeps nothing of an earlier lease
and builds cold at each take, per `design@worktree-pool@slot-persistence`.
The cost: a file written into a slot by mistake, or kept there past the release, is lost at the
slot's next take.

**Relies on:**

- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `design@worktree-pool@release-relinquishes-the-slot`
- `design@worktree-pool@take-resets-slot`

### The take's reclamation runs with no word of the owner `##clean-needs-no-owner-word`

The discard, the reset and the clean of `design@worktree-pool@take-resets-slot` and
`design@worktree-pool@take-deletes-unignored-untracked-files` run at each take with no word of the
owner, and no file of a slot asks for a decision of its own. `goal@owner-direction-and-authority` reserves to
the owner every action that cannot be undone. The owner's decision here is the release contract,
taken once for every slot, managed or manual, old or new, per
`design@worktree-pool@release-relinquishes-the-slot`. A release then applies it. Its rival
reading, by which each irreversible deletion is the owner's to take, would hold every take that
finds an edit in a released slot for a word of the owner, which is the skipped slot that contract
replaced.

What stays the owner's is unchanged: `release --force`, since the holder may still run, per
`design@worktree-pool@no-timeout-frees-a-lease`, and `prune`, since it deletes scratch directories
that can hold a report's only copy, per `design@worktree-pool@slot-pruning`.

**Relies on:**

- `design@worktree-pool@release-relinquishes-the-slot`

### The take's clean keeps one ignored path, the target directory its lease assigns `##clean-keeps-ignored-paths`

The path kept is the target the take prints for the slot and the dispatch exports as
`CARGO_TARGET_DIR`, per `design@worktree-pool@take-output`: the project's `target/` in the slot,
under the project's path from the worktree's top where the project lies in a subdirectory of its
repository. The pool assigns it, so the clean needs no read of Cargo's configuration, and a
`build.target-dir` set elsewhere changes nothing of what it keeps. The library spells the
exclusion as a pattern anchored at the worktree's top, with every character git reads as a glob or
as a pattern prefix escaped, so it matches that one directory alone, and then checks the
leftovers: an unanchored `target` would keep every directory of that name at any depth, an
experiment's own among them.

The target is a cache only where it is the slot's own directory. `verify_cache` of
`path@worktree-pool@src/unrecorded.rs` checks, before the reset and after it, that each component
of its path from the slot's top is a plain directory or absent, never a link, and that the index
tracks nothing under it; a project prefix that git cannot spell as a plain relative path is refused
by the clean. A slot whose target fails is refused, per `design@worktree-pool@take-resets-slot`,
rather than cleaned through a link or past a tracked path. A build kept there is a cache, never
evidence.

The nearest rival keeps every ignored path, which loses to the contamination of
`design@worktree-pool@take-deletes-unignored-untracked-files`. The rival that reads Cargo's
configuration for the target's name reads a value the lease already holds, and a configuration an
experiment changed could name another directory.

**Relies on:**

- `design@worktree-pool@take-output`
- `design@worktree-pool@take-deletes-unignored-untracked-files`

### A take refuses a slot whose `target/` the project's ignore rules, or the clone's exclude file, do not ignore `##clean-under-the-pin`

Every git invocation of the library runs with the per-user ignore file pinned away, per
`design@git@per-user-ignore-file-pinned`, so a `target/` that only a user's global excludes file
ignores counts as untracked and not ignored for every tool of the library. A take therefore asks,
with `ignores` of the library, whether `target/`, spelled with its trailing slash, is ignored by the
rules that count under the pin: the project's ignore files and the clone's `.git/info/exclude`. The
slash is needed since git matches a directory rule against a spelling with no slash only where the
directory exists, per `issue@model@an-ignored-path-with-no-slash-passes-by-build-state`, and a new
slot holds no `target/` yet. Where it is not ignored, the take refuses and names the rule to add:
`/target/` in the project's `.gitignore`, the line `cargo new` writes as `/target`, or in
`.git/info/exclude`.

The take's clean keeps the assigned target by its own exclusion, per
`design@worktree-pool@clean-keeps-ignored-paths`, so the refusal no longer protects the build from
the clean. It protects the generated build output from being tracked, and the commands a slot's
user runs in the assigned checkout: the tree-changing history commands and the gate `clean` judge a
checkout clean after a build only where its build output is ignored. The review's invariants ask a
reviewer for a target directory the project's ignore rules cover, so the ask is one workflow
guidance makes of a review's build.

It asks twice: before any write, in the worktree it runs in, so the common refusal writes nothing;
and in each slot after the reset and before the clean, since the rules that count are those of the
commit taken, so a refusal there runs no clean and removes the take's leases. For a project that
lies in a subdirectory of its repository, the `target/` asked of, and printed, is the one under the
project's directory, at the same path from the top in each slot, since that is where the project's
build writes, and the rule named goes in that directory's `.gitignore`.

**This is an ask of a target project**, per `design@knowledge-architect@ask-by-reliance`: the take and the commands
run in its slots rely on it, and knowledge-architect ships no other mode that serves its absence, so
this head states the ask and holds it on this argument, setup guidance lists it, and the crate's
README states it. **The take's refusal holds the ask, not a rule of the checker**, consistent with
`design@knowledge-architect@ask-checked-where-cheaper`: the take asks the question mechanically, under the rules
that count, at each use and before any write, and names the rule to add, so each tool that relies
on the ask checks it where it relies on it, and a project that never takes a slot meets no finding.
`klarch worktree feature` relies on it too and refuses the same way, per
`design@worktree-pool@feature-worktree-verb`, since `git worktree remove` refuses a feature worktree
holding an untracked build. `klarch history move-commits` and `klarch history squash-scattered`
rely on it too: `worktree_clean` runs under the same pin, so their refusal of a working tree that
is not clean, per `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip`,
reads such a `target/` as untracked and refuses every rewrite, naming the two homes of a rule. The
gates library's gate `clean` relies on it too, per `design@gates@the-clean-gate`: it reads the tree
through `worktree_clean` after the run has written its logs under `target/`, and names the rule to
add where a path it lists lies there.
The checker does not check it, so a Migration entry names it, per
`design@knowledge-architect@ask-read-at-adoption-and-at-its-pin-move`.

The nearest rival drops the take's refusal now that the clean names the target itself: a slot's
build would then read as untracked to the history commands and the gate `clean` run there, and
could be committed by an experiment. A check past the library that honours the global excludes
file is a new instance of `issue@git@tools-run-git-past-the-wrapper`.

**Relies on:**

- `design@git@per-user-ignore-file-pinned`
- `design@knowledge-architect@ask-by-reliance`
- `design@knowledge-architect@ask-checked-where-cheaper`

### A take prints a build job count per slot: the machine's parallelism divided by the number of agents, at least 1 `##build-jobs-bound`

For a take of N agents, a take prints for each slot a job count, the machine's available
parallelism divided by N, at least 1, which a manual caller can use as `CARGO_BUILD_JOBS`.
Managed workers leave Cargo parallelism alone. A driver can serialize
expensive preparation before workers begin their own investigations.
Slots that persist make the count less needed and not unneeded: a new slot's first build, or a
change to a crate every other crate depends on, rebuilds most of the project in every slot of the
take at once.

The nearest rival prints no count and leaves each build at Cargo's default. In the instance the
issue named in `design@worktree-pool@slot-persistence` counted, eleven cold builds at Cargo's default
job count ran a machine of 30 GB of memory and 32 logical CPUs, 16 physical cores as the owner reported, out of
memory, and finished after a restart
with `CARGO_BUILD_JOBS=3` each; the owner reported that other processes of the owner's ran during
the first attempt and were stopped before the second, so the count alone is not shown to have
prevented the failure.

The parallelism divided is the count of logical CPUs that `std::thread::available_parallelism`
returns, the count Cargo's own default job count takes. The rival divides the physical cores: Rust's
standard library gives no count of them, and the bound shares among N agents what one build at
Cargo's default would take, so it divides the count that default counts.

### `take` prints its take id and a line per agent, or one JSON object with `--json`, and `list --json` is one JSON object `##take-output`

The take prints a line with the take id, then one line per agent with its slot number, the slot's
path, the target, the scratch directory and the job count; with `--json`, one JSON object on stdout,
`{"take", "commit", "slots": [{"agent", "kind", "slot", "path", "target", "scratch", "jobs"}]}`,
which a saved workflow takes whole as its arguments. `list --json` is one object with a `slots`
array and a `takes` array. A dispatcher can correlate the slots with their takes.

The nearest rival, one JSON object per slot, one per line, is no value a workflow's arguments, or
any reader that parses the output whole, take without joining the lines first.

### `take` prints every warning on stderr, in both modes `##warnings-on-stderr`

Every warning of `take`, a stale lease or a skipped slot, goes to stderr whether `--json` is given
or not, so
stdout stays one value, per `design@worktree-pool@take-output`, and a brief that copies it carries no
warning to its agent.

The nearest rival, warnings in the JSON, as a `warnings` field, would be carried to each agent by a
brief that copies stdout.

**Relies on:**

- `design@worktree-pool@take-output`

## Scratch directories `group:scratch-directories`

### A take makes one scratch directory per agent, named by the agent under the take's id `##scratch-per-agent-of-a-take`

One take is one batch, such as one review. The take id is its UTC time as
`YYYYMMDD-HHMMSS`, with `-2`, `-3` and so on for collisions. Reserve the id with
an exclusive regular file at `<common>/klarch/scratch/<take id>` where older
binaries create a directory. Otherwise two takes in the same second could each
create their own scratch directory and overwrite one shared take record.
Exclusively create `<pool>/scratch/<take id>/` and give each agent a directory
`<pool>/scratch/<take id>/<agent>/` holding one file, the
`Cargo.toml` of `design@worktree-pool@scratch-holds-a-workspace-of-its-own`. It refuses an agent
name given twice, and a name or a kind outside ASCII letters, digits, `-` and `_`, with exit 2,
writing nothing, so each is a directory name on every system the tools run on, and never `..`. The
take id reads in order in `list` and by eye; an id the caller passes costs the dispatcher a choice
and a refusal on a collision, and a counter tells nothing. The take's record,
`<common>/klarch/takes/<take id>`, a JSON object, holds its time, its agents and slots, and the
time its last lease ended, by a release or by the take itself where it failed after its first
write.

The scratch directories sit outside every slot, so the clean of a slot never reaches them. Naming
the scratch by the agent within a take tells whose report a directory holds with slots that stay
anonymous; the rival that names the slot by its agent for that keeps the costs of slots named by
axis: two sessions compete for one name, and every name ever used keeps a warm `target/` of its own.

### Each agent's scratch directory holds the `Cargo.toml` of a workspace of its own `##scratch-holds-a-workspace-of-its-own`

A take writes into each agent's scratch directory, as it creates it, a `Cargo.toml` that holds
`[workspace]` and `resolver = "2"` alone, which makes the directory the root of a workspace of its
own. A scratch directory lies inside the main checkout's directory, per
`design@worktree-pool@pool-location`, and Cargo searches the parent directories of a new package
for a workspace root: without the file, `cargo new` run in a scratch directory adds the package to
the main checkout's `[workspace] members`, and the next cargo command that resolves that workspace
writes the package into its `Cargo.lock`, an edit of the live tree its agent does not see, where
review guidance forbids a reviewer any edit of the live tree. With the file, Cargo adds the
package to the agent's file and keeps the lock file beside it. The test
`a_package_made_in_a_scratch_directory_leaves_the_main_workspace_unchanged` of
`path@worktree-pool@src/take.rs` takes the measurement again.

The `resolver` key keeps the feature resolution a package made today gets on its own: a virtual
workspace that names none defaults to resolver 1, under which a feature a build dependency enables
reaches the normal build too, and Cargo warns at each command. `"2"` is read by every cargo since
1.51; `"3"`, the default of edition 2024, adds only the choice of dependency versions by
`rust-version`, and a cargo older than 1.84, which a project's own `rust-toolchain.toml` can select
in a scratch directory, refuses to read it. The source is the section on resolver versions of
Cargo's reference page on the dependency resolver.

What an agent meets in its scratch directory: `cargo new <name>` works there, and `cargo init` in
the directory itself refuses, since it already holds a manifest; a cargo command that names a
package of the project, such as `cargo klarch`, refuses there, exit 101, the package not found in
the scratch workspace, where without the file the same command builds and runs the main checkout's code
against the main checkout rather than the commit the agent's slot holds. Such a command runs in the
agent's slot.

The nearest rival, one such file at `<pool>/scratch/`, would keep every package made in a scratch
directory out of the main checkout's workspace with one file written once. It loses because Cargo
writes each package made under it into that file's `members`, as `<take id>/<agent>/<name>`, and
once `prune` deletes a take directory listed there, every cargo command under any other take fails,
exit 101, a member's manifest missing. Measured with cargo 1.98.0, in a directory outside any
workspace:

```sh
mkdir -p r/t1/a r/t2/b && printf '[workspace]\nresolver = "2"\n' > r/Cargo.toml
(cd r/t1/a && cargo new -q --vcs none p) && (cd r/t2/b && cargo new -q --vcs none q)
rm -r r/t1 && (cd r/t2/b/q && cargo build)    # exit 101: failed to load manifest for member r/t1/a/p
```

**Relies on:**

- `design@worktree-pool@pool-location`

### No verb but `prune` deletes a scratch directory `##take-deletes-no-scratch`

Another session can take the same slot immediately after release.
Keep scratch separate from checkout reuse. Managed workers preserve
reports and selected files through execution, but a manual caller can
still have its only copy in scratch. Releasing a checkout gives no
indication that the caller has collected those files.

### A take makes the scratch directories under the pool and prints them, and its caller names no path `##scratch-in-command`

A take creates every scratch directory of its batch under `<pool>/scratch/` and prints
each beside its slot, so the caller chooses and passes no path, and every take's reports sit in one
place, where they are found later. The nearest rival, a root the caller names, `take --scratch
<root>`, costs the dispatcher a path to choose at each batch and spreads the reports over as many
places as callers chose.

## Pruning `group:pruning`

### `list` shows each slot and each take, and `prune` removes the free slots and the take directories unused for an age its caller states `##slot-pruning`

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

## Feature worktrees `group:feature-worktrees`

### Feature worktrees share the principal checkout's pool `##feature-worktrees-under-the-common-directory`

Place new feature worktrees at `<pool>/features/<name>`, beside the slots, per
`design@worktree-pool@pool-location`. A session enters its feature worktree by
changing to the directory printed by `klarch worktree feature`. A pool query
from there must reach exactly the same slots as one from the principal checkout.

Using the harness's .claude/worktrees/ would require a separate
location policy. Claude Code's `--worktree` also prefixes the branch name with
`worktree-`, per the historical Claude worktree investigation.
A directory outside the checkout risks repeated permission prompts and a change
of directory that lasts only one call.

A transcript can outlive the worktree. Give the caller both possible paths,
including `<common>/klarch/features/<name>`, even after removal. A directory name
alone can match two branches, as recorded in
`issue@worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed`.

The session accepted the cost of inheriting Cargo configuration from the principal
checkout to avoid those prompts. A branch that removes a key can still build with
that key locally. A clean checkout in CI tests the branch without the
principal checkout's configuration.

**Relies on:**

- `design@worktree-pool@pool-location`

### `klarch worktree feature` makes a feature worktree on a new branch `##feature-worktree-verb`

`klarch worktree feature <branch> [--at <commit>]` makes a linked worktree at
`<pool>/features/<name>`, per `design@worktree-pool@feature-worktrees-under-the-common-directory`.
It creates the branch at the requested commit or the caller's HEAD. Each `/` in the
branch becomes `+` in the directory name.

A refusal exits 2, per `design@cli@exit-code-ladder`. Check the following before creation.

- Ask `git check-ref-format --branch` before computing the path so no name reaches outside
  `features/`. Refuse `@` too. In a scratch repository with Git 2.53.0,
  `git worktree add -b x -- <dir>/@ HEAD` exited 255 after creating `refs/heads/x`.
- Refuse `GIT_INDEX_FILE` because the checkout would run against another index. Require
  ignore coverage for the pool and for `target/` in the caller's worktree.
- Require a commit and an unused branch. Check the destination in both layouts so an
  older worktree with the same encoded name remains intact.

Reserve the encoded name under `<common>/klarch/features/` first so an old
binary cannot create an alias. Create the directory exclusively under
`<pool>/features/` before invoking
`git worktree add -b`. The parent directory can already have been made when the
exclusive create detects a collision. What a failed run removes is
`design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`. Print the absolute
path alone on the first line for the session to use, then
`branch <branch> at commit <sha>`. Both lines are internal, per
`design@knowledge-architect@printed-output-internal-unless-named`. A feature worktree
holds no lease, slot state or take record.

The tool takes on this task at the owner's request, per
`design@knowledge-architect@shared-product-scope`. Instructions that compute the location
and run `git worktree add -b <branch>` would duplicate the path policy in every
project. A change to `design@worktree-pool@pool-location` could then leave those
instructions pointing to the wrong directory without a check reporting it.

- **The exclusive create before the add**, as `design@worktree-pool@slot-naming` has `take` create a
  slot's directory: git accepts an existing empty directory, and creates the branch before it
  refuses a path, measured with git 2.53.0 in a scratch repository, where
  `git worktree add -b a -- <empty> HEAD` over an existing empty directory exited 0, and
  `git worktree add -b b -- <full> HEAD` over a directory holding a file exited 128 with
  `refs/heads/b` made, so a check that the path is free lets two runs naming `a/b` and `a+b` share
  one directory.
- **`+` for `/`**: a nested directory would be left empty by `git worktree remove` of its last
  worktree, and the exclusive create refuses the second of `a/b` and `a+b`.
- **HEAD of the worktree it runs in** by default, as `take` does: from the main checkout, which holds
  the main branch per setup guidance, that is the main branch's
  head.
- **The refusal of an unignored `target/`**, asked in both worktrees: `git worktree remove` refuses a
  worktree holding an untracked file, so a build no rule ignores would block the removal.
- **No mode reads a harness's hook input**, per `design@worktree-pool@feature-worktree-takes-no-hook-input`,
  and **the worktree builds in its own `target/`**, per
  `design@worktree-pool@feature-worktree-builds-in-its-own-target`.
- **No verb removes a feature worktree**: removal stays with Git, and the session's exit does it, per
  session guidance. git refuses to remove a worktree holding uncommitted content, and the project's
  checks before a merge establish that every commit landed, so plain git after those checks loses
  nothing. A verb that removed the worktree and its branch after checking, with `git cherry`, that
  every commit of the branch has an equivalent patch on the main branch would be wrong where it
  matters most: `git cherry` compares patch identifiers, so it reports as not landed a commit whose
  patch a rebase merge changed in resolving a conflict, measured with git 2.53.0 in a scratch
  repository, where a branch's commit rebased with a conflict resolved and fast-forwarded onto the
  main branch was printed with `+` by `git cherry main <branch>`.


**Relies on:**

- `design@worktree-pool@feature-worktrees-under-the-common-directory`
- `design@cli@exit-code-ladder`

### A failed feature command removes only its own unchanged checkout and branch `##a-failed-feature-run-leaves-nothing-of-its-own`

Where git refuses the `git worktree add -b` of `design@worktree-pool@feature-worktree-verb`, the run
removes the worktree's directory it created, still empty. If checkout finishes with an unexpected branch, commit, hidden entry or
tracked change, keep the checkout for investigation. Verify the symbolic
target even when both branches reach the requested commit. Three other failures
come after git made the worktree and the branch: git failing after its checkout, as a failing
`post-checkout` hook makes it, measured with git 2.53.0 and taken again by the test
`a_failure_of_git_after_it_made_the_worktree_removes_it_with_its_branch` of
`path@worktree-pool@src/feature.rs`; a `target/` no rule ignores in the new
worktree, at its commit, which an `--at` commit or a rule held uncommitted in the worktree it runs
in leaves unignored, and which git cannot tell before the checkout exists; and a stdout that cannot
be written. On each it attempts to remove the worktree and the branch while it still points at the commit it
made it at, since a branch moved since then holds commits the run did not write, per
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`; it exits 2, and names anything a
removal left. Keep a worktree with hidden index entries, tracked changes or a changed HEAD, and its
branch, for inspection: a feature worktree is no slot and no release relinquished what it holds,
so the disposal of `design@worktree-pool@release-relinquishes-the-slot` never reaches it. The rival, keeping what git made and
naming it in the error, loses: the next run under the same name is refused by the branch and the
path it left, and a session would then need `git worktree remove` and `git branch -D`, which would require establishing that the branch has no work to lose.

**Relies on:**

- `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`

### `klarch worktree feature` reads no harness's worktree hook input `##feature-worktree-takes-no-hook-input`

The verb has no mode that reads the JSON of Claude Code's `WorktreeCreate` hook on stdin, which would
make the feature worktree of a session the harness spawns in a worktree of its own. Such a mode,
`--hook`, would make the feature worktree under the name the hook gives and print the path; it was
measured to work, a hook placing a session's worktree at `.git/klarch/features/hooked-x`. It is not
kept: the owner reported that, with remote control, the owner would probably not use the harness's
automatic worktrees; no project is known to use the spawn mode it serves; and its settings entry is
a one-time setup with no place a project gets it from,
`issue@methodology@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`. The owner also
reported that the owner or another target project could want to use that spawn mode later: a
project that comes to use it reopens this head.

### A feature worktree builds in its own `target/`, which nothing seeds `##feature-worktree-builds-in-its-own-target`

Each feature worktree builds in its own `target/`, from cold at the branch's first build. One cold
build per branch is small next to the usually 10 to 15 cold builds per branch that reviews needed before the
pool, as the owner reported. A target seeded from a slot loses: a build is tied to its checkout,
per `design@knowledge-architect@a-build-is-tied-to-its-checkout`, so the seeded build rebuilds. A
slot reserved for the branch loses too: it would add to the pool a lease held for a branch's life, a second kind of lease that `take`,
`release`, `list` and `prune` would each tell from a reviewer's, to save that one cold build, while
a slot is reset by its next take. Its cost: a
user-level `CARGO_TARGET_DIR` sends every feature worktree's builds to one directory. The rival, an instruction at each build to
set the target directory, loses: the session ranked one build command in every checkout above
keeping the builds of a user who sets that variable apart, which no goal ranks.

**Relies on:**

- `design@knowledge-architect@a-build-is-tied-to-its-checkout`

### The pool's files carry no format version `##pool-holds-no-format-version`

No file of the pool states the version of the format it was written in, and no binary checks one,
though binaries of two versions of knowledge-architect may act on one pool at once, as sessions
running in their own feature worktrees, each with the binary its branch builds, do. A binary that
cannot read a file of the pool degrades to a skip: missing or unreadable ownership or lease
information precludes reclamation, so `take` and `prune` skip a slot whose state, take record or
marker they cannot read, per `design@worktree-pool@take-resets-slot`; a lease whose text it cannot
parse reads as held by another tool, which no take resets. The pool no longer asks which commits
only a slot's HEAD reaches, since a release relinquishes them, per
`design@worktree-pool@release-relinquishes-the-slot`, so an unreadable record no longer guards a
commit. An older binary that still skips dirty slots keeps more than the contract asks, and loses
nothing. The nearest rival writes a version into the pool and has every binary check it; it loses
because the behaviour above costs at most a skipped slot, never a lease, and never a byte a release
did not relinquish.

**Relies on:**

- `design@worktree-pool@take-resets-slot`
- `design@worktree-pool@release-relinquishes-the-slot`
