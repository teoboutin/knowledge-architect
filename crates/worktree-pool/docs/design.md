# Design

How worktree-pool is built, and why. Each level-three heading is one decision with its standing
argument. What the Component is for is `design@knowledge-architect@pool-component`.

## Dependencies

### The pool depends on no crate of the workspace but `git` `##pool-depends-on-git-alone`

The pool needs nothing of the workspace's crates but `git`: it takes no decision about a project's
documents, so it reads no manifest, no model and no check, and of `check` it would use the writer to
stdout alone, one function with its test. The rival, a dependency on `check` for that writer, builds
the checker into every build and every test of the pool, `model`, `cargo-reader`, `agent-skills` and
`toml` among its dependencies, so a race of two takes or a lease's age is no longer judged with none
of the checker built, and every change of the checks rebuilds the pool's tests, to save one function
and its test. `design@query@query-depends-on-no-check` keeps `query` off the checks on a ground of
the same kind: each of the checks can change with no change there.

## The pool on disk

### A slot outlives its lease, with its build, so its next take builds incrementally `##slot-persistence`

A slot is a linked worktree that no verb but `prune` removes: `release` ends its lease and leaves
the slot, its `target/` and the scratch directories of its take. A slot exists once git has added
its worktree and the take has written its state: a worktree git made before it failed, as a
`post-checkout` hook that fails makes it, holds no state, no lease and no build, and is no slot. The next take of the slot, at
another commit, detaches it there and builds over the target directory the earlier lease left, so
cargo recompiles what the change reaches, and every slot path stays fixed, which keeps the value
`design@knowledge-architect@a-build-is-tied-to-its-checkout` ties a build to constant for the slot.
It serves `goal@tasks-a-tool-does-better-are-the-tool-s`, by which a tool makes and reuses the
worktrees of a batch of agents.

The nearest rival, a worktree made at each review and removed at its end, builds cold for every
agent of every review: the issue that recorded the review's worktrees, `path@elsewhere@docs/open-issues/the-review-s-worktrees-and-scratch-directories-are-made-by-hand.md`, which the commit "[plans, knowledge-architect, agent-skills] The spec of permanent worktree slots: `klarch worktree` keeps a pool of detached worktrees per clone" deleted, on main, counted 0.7 to 2.3 GB of build output per reviewer in one of its ten
sessions, from 2026-10-31 to 2026-11-25, and 32 GB of builds left in one session's scratch
directory. It spends the same disk at the peak of a review as a pool does, since every agent of a
batch holds a worktree while it runs:
`rejected@worktree-pool@worktree-made-and-removed-per-review`. One target directory shared by
every worktree, in place of a slot's own, costs a rebuild at each switch between checkouts and a
wait on the build lock, where every target is tied to its checkout.

**Relies on:**

- `design@knowledge-architect@a-build-is-tied-to-its-checkout`

### The pool sits under git's common directory `##pool-location`

Slots are `<common>/klarch/worktrees/<n>`, the scratch directories `<common>/klarch/scratch/`, the
pool's own state `<common>/klarch/slots/` and `<common>/klarch/takes/`, and the feature worktrees
`<common>/klarch/features/<name>`, per `design@worktree-pool@feature-worktrees-under-the-common-directory`, `<common>` being the
directory `common_dir` of the `git` library answers, from the main worktree or a linked one alike.
`common_dir` fails with git's reason where git cannot say, per `design@git@failed-git-is-an-error`,
since a pool made elsewhere is a write in the wrong place. git walks no file of its common
directory, so the checker's walk never meets a slot, no ignore rule and no rule of the checker are
needed, and `cargo clean` does not reach the pool. Measured on Linux, in a scratch repository and in
this repository: a slot under `.git/klarch/` is an
ordinary worktree, `rev-parse --show-toplevel` gives the slot and `--is-inside-git-dir` gives
`false`; `git gc`, `git worktree prune` and `git fsck` leave the slot and its record; cargo builds
inside it; the main checkout's `git status` stays empty; and an agent the `claude` harness
dispatches is allowed its Bash, Edit and Read tools there. The measurement is taken again by those
commands run in a slot, `git status` in the main checkout, `cargo build` in the slot, and one agent
dispatched with the slot as its worktree. Windows and macOS were not measured, but for the main
checkout's status, which the test
`a_detached_worktree_under_the_common_directory_leaves_the_main_status_empty` of
`path@git@src/worktree.rs` holds on the three systems the gates run on.

Every worktree of the clone answers the same `<common>`, so a take run in a feature worktree leases
a slot of the one pool, measured in a scratch repository: from a worktree at
`.git/klarch/features/feat-x`, `git rev-parse --git-common-dir` printed the main checkout's `.git`;
the test `the_pool_is_shared_from_a_feature_worktree_and_never_counts_one_as_a_slot` of
`path@worktree-pool@src/feature.rs` takes slots from a feature worktree and lists them from the main
checkout.

The cost of the location: a slot lies inside the main checkout's directory, so
a cargo started there also reads the Cargo configuration files of the main checkout's directories above it, per
Cargo's documentation of its hierarchical configuration: a slot taken at a commit whose own Cargo
configuration file lacks a key the main checkout's file holds builds with the main checkout's
key, and a test whose result depends on the Cargo configuration therefore runs in no slot, as
`design@agent-skills@cargo-configuration-outside-the-pool` says. A package made in a directory of the
pool that holds no `Cargo.toml` of its own would join the main checkout's workspace, which Cargo
finds above it: a slot and a feature worktree hold the project's own, and each agent's scratch
directory a take makes holds a workspace of its own, per
`design@worktree-pool@scratch-holds-a-workspace-of-its-own`; the pool's other directories are no
agent's working directory.

The nearest rival, `.klarch/worktrees/` in the project's tree, needs an ignore rule and a rule of
the checker requiring it, while git walks no file of its common directory, so a pool under
`<common>/klarch/` needs neither.
`target/klarch-worktrees/` is deleted by `cargo clean`, which leaves git's records of the slots
stale until `git worktree prune`; a user cache directory outside the project lies outside the
harness's working directory, where the harness may ask for a permission at each action of an agent.
The feature worktrees lie beside the slots, per
`design@worktree-pool@feature-worktrees-under-the-common-directory`.

### Slots are numbered, and the pool grows only when no slot is free `##slot-naming`

A slot is `<n>`, a number from 1, and names no agent and no axis. A take leases a free slot for each
agent, and makes a new slot, the next number, only where none is free, so the pool's size is the
peak number of agents leased at once. A new slot's directory is created exclusively before
`git worktree add` fills it, since git accepts an existing empty directory, so two takes that pick
one number at once never add two worktrees at one path: the loser moves to the next number.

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
class words are each project's own, so the installed text cannot name them. And a partition makes a
cold slot while slots of the other class are free, where cargo shares the dependencies' artifacts
between a partial build and a whole one, so a slot used for both stays warm for both. The cost: a
slot that ran one whole build uses a whole build's disk.

**Relies on:**

- `design@git@lease-file-owner`

## Leases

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
ended no lease, per `principle@exit-code-ladder`.

The nearest rival, a release named by slot alone, could not tell its own take's lease from
another's. The take id given as an option, `--take <take id>`, adds one word to every release that
names its take.

### No timeout frees a lease: a take skips a held slot and reports a lease older than 24 hours with its holder `##no-timeout-frees-a-lease`

A lease left by a session that ended without its release is never taken by a timeout. A take skips
it and takes or makes another slot, `list` shows it with its holder and its age, and a take prints
on stderr each lease of the pool older than 24 hours, with its holder, aged by the time the holder's
text holds. `release --force <slot>...` ends the named slots' leases whatever take holds them; it is
run by the owner or on the owner's word, per `goal@the-owner-decides`, since the holder may still
run and the next take resets the slot under it, which cannot be undone, and
`design@agent-skills@pool-deletions-are-the-owner-s` keeps it out of every instruction of the
installed text.

24 hours is longer than any review or audit pass the issue named in
`design@worktree-pool@slot-persistence` described, each held within one session, so a lease printed is one no running batch holds; a bound
of one working day, 8 hours, is passed by a long audit pass while its leases are live.

The nearest rival, a lease stolen after a timeout, takes a slow agent's live lease, and the next
take resets the slot under it; a stale lease costs one slot's disk, which `list` and the warning
show.

## Taking a slot

### A take skips a slot holding what the project records nowhere else, and detaches the others at its commit `##take-resets-slot`

A take checks its arguments and `GIT_INDEX_FILE`, resolves `--at` to one commit with `commit_of`,
and asks the ignore question of `design@worktree-pool@clean-under-the-pin` in the worktree it runs
in, each before any write. Then, for each slot it leases, in this order: where the slot's tracked
files differ from its HEAD, its git directory holds a mutation record, or its HEAD reaches a commit
that no ref of the repository reaches and that the commit its last take detached it at does not
reach, the take removes its lease, skips the slot, reports it on stderr, and takes or
makes another; otherwise it detaches the slot at the commit, asks the ignore question again in the
slot, and cleans it, per `design@worktree-pool@take-deletes-unignored-untracked-files`. A slot the
take makes, detached at the take's commit, holds nothing of an earlier lease, so the take resets it
without judging what it holds.

A mutation record is the path `git rev-parse --git-path knowledge-architect-mutate` names in the
slot, `MUTATE_RECORD` of `path@worktree-pool@src/lib.rs`: a run killed between its mutation and
its restore leaves there the only copy of the pre-image, per
`design@mutate@record-lives-in-the-git-directory`, and the reset would run over the mutant. A
tracked change is work no commit holds. A commit the slot's HEAD reaches that no ref reaches and
that its last take's commit does not reach, asked with `unreached_commit_since` of the `git`
library, is a commit made in the slot, which the detach leaves to the slot's reflog alone and the
removal of the slot drops, after which `git gc` can delete it. The last take's commit is the
`commit` of the take record the slot's state names. That commit and its ancestors are never such a
commit, whether a ref reaches them or not: a reword, a rebase or a rebase merge gives a branch's
commits new object names, after which no ref reaches the commit of a take made before it, so the
rival that skips every slot whose HEAD no ref reaches skips every slot of the pool after each such
rewrite, for good. A slot whose state or take record is missing or unreadable has no last take's
commit, and every commit its HEAD reaches that no ref reaches, its HEAD included, is then a reason
to skip it: the pool cannot tell the commit a take detached it at from a commit made in it, and a
reset or a removal that drops the only copy of a commit cannot be undone, where a skip costs one
slot, which a branch made at its HEAD frees. None is a byte of the kind the clean may delete, which
`principle@a-tool-s-writes-lose-nothing-the-project-wrote` counts as no byte the project wrote, so
a reset over it would lose a byte the project wrote.

**Relies on:**

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
- `design@mutate@record-lives-in-the-git-directory`

### A take deletes, in each slot it detaches, the untracked files no ignore rule that counts under the pin covers `##take-deletes-unignored-untracked-files`

After it detaches a slot at the take's commit and asks the ignore question again there, a take
runs the clean of `design@worktree-pool@clean-keeps-ignored-paths` in the slot, through the `git`
library, under the per-user ignore file pinned away. The clean deletes the bytes an earlier lease
left in the slot outside the commit taken, which
`principle@a-tool-s-writes-lose-nothing-the-project-wrote` counts as no byte the project wrote, a
slot being a directory the pool keeps for its own reuse across takes and the next take resets,
apart from the project's working copy; it deletes those alone, since a take skips a slot holding
what the project records nowhere else, per `design@worktree-pool@take-resets-slot`.

A slot is such a directory because no one keeps work in it. The review's invariants send every
agent's working files to its scratch directory, which sits outside every slot and which `take`
never deletes, and durable branch work, where commits are made, takes no slot, per
`design@agent-skills@branch-work-takes-no-slot`, so the untracked bytes of a slot outside its commit are what a
throwaway run left. The pool serves every worktree an agent needs, throwaway work included, per
`design@agent-skills@slot-users`, but that of a test whose result depends on the Cargo
configuration, which runs in no slot, per `design@agent-skills@cargo-configuration-outside-the-pool`,
so that a slot with a warm build is reused after throwaway work
too: each agent then builds over the target directory an earlier lease left rather than cold, and
the dispatching session spends no action and no choice on making and removing a worktree for that
work.

The rival of the clean keeps those files: `take` skips a slot that holds an untracked file no
ignore rule covers, and reports it, such a slot removed only by `prune` on the owner's word. Every
throwaway run that leaves a file then takes its slot out of reuse, and where no other warm slot is
free the next `take` makes a new one that builds cold. The clean over that rival, which no goal
ranks: the session ranked a slot taken out of reuse until a hand frees it, with the cold build of
the slot made in its place, above a file an agent wrote into a slot by mistake, a write the
review's invariants already forbid, lost at the slot's next `take`.

**Relies on:**

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
- `design@agent-skills@branch-work-takes-no-slot`
- `design@agent-skills@slot-users`
- `design@worktree-pool@take-resets-slot`

### The take's clean runs with no word of the owner `##clean-needs-no-owner-word`

The clean of `design@worktree-pool@take-deletes-unignored-untracked-files` runs at each take with
no word of the owner. `goal@the-owner-decides` reserves to the owner every action that cannot be
undone; read so that deleting what a tool's earlier run left in a directory the tool keeps for its
own reuse is no such action, over the reading by which every deletion that cannot be undone is the
owner's, which would hold every take that finds such a file for a word of the owner: the owner
chose among the readings the goal admits. Such a deletion is that of a scratch directory emptied on
a timer, which needs no word of the owner either: what it deletes was never work of the project, so
nothing the project holds is lost.

**Relies on:**

- `design@worktree-pool@take-deletes-unignored-untracked-files`

### The take's clean deletes no path the ignore rules that count under the pin cover, so it needs no target directory's name `##clean-keeps-ignored-paths`

The clean of `design@worktree-pool@take-deletes-unignored-untracked-files` is `git clean -fd`, run
under the per-user ignore file pinned away, per `design@git@per-user-ignore-file-pinned`, so it reads only the ignore rules that count under the
pin: the project's ignore files and the clone's `.git/info/exclude`. It deletes no path those rules
ignore, `target/` among them, since a take refuses a slot whose `target/` they do not ignore, per
`design@worktree-pool@clean-under-the-pin`, so it never needs the target directory's name, which
`build.target-dir` can change; an ignored file whose path the commit taken tracks is written over
by the detach, since `git checkout` treats an ignored file as one it may overwrite.

The nearest rival, `git clean -fdx -e target`, deletes ignored build inputs, and must read Cargo's
configuration for the target directory's name.

**Relies on:**

- `design@worktree-pool@clean-under-the-pin`
- `design@git@per-user-ignore-file-pinned`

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
The review's invariants ask a reviewer for a target directory the project's ignore rules cover, so
the ask is one the installed text makes of a review's build.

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
array and a `takes` array. The dispatch that reads the output is `design@agent-skills@dispatch-shape`.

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

## Scratch directories

### A take makes one scratch directory per agent, named by the agent under the take's id `##scratch-per-agent-of-a-take`

One take is one batch, such as one review. A take makes its take id, the UTC time of the take as
`YYYYMMDD-HHMMSS`, by an exclusive create of `<common>/klarch/scratch/<take id>/`, adding `-2`,
`-3` and so on where that exists, as for two takes in one second, and creates
`<common>/klarch/scratch/<take id>/<agent>/` for each agent it names, holding one file, the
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
`skill@knowledge-architect-review@review-invariants` forbids a reviewer any edit of the live tree. With the file, Cargo adds the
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

The nearest rival, one such file at `<common>/klarch/scratch/`, gains members that `prune` deletes:
`rejected@worktree-pool@one-scratch-workspace-at-the-root`.

**Relies on:**

- `design@worktree-pool@pool-location`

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
size of its `target/`, and each take directory with its age. Each field serves a choice the pool
leaves to the one who reads it: the last use and a take's age are what `--unused-for` compares, so
the age to state is read from them; the size of `target/` is the one cost of a stale slot; a lease
with its holder and its age shows a lease left by a holder that no longer runs, which only
`release --force` ends; the last take and kind show what a slot last built, which a kind word
prefers. The rival, a slot's path and lease alone, leaves each of those choices to a guess. `prune --unused-for <days>` removes,
through the `git` library, each free slot whose last use, the later of the two times of its state,
is older, by `git worktree remove` without `--force`, then `git worktree prune`; and each take
directory with its record whose take ended its last lease that long ago, aged by the take's record,
not the directory's modification time. It never removes a leased slot, nor a take directory whose
take still holds a lease. It skips a free slot whose tracked files differ from its HEAD, whose git
directory holds a mutation record, or that holds a commit no ref reaches past its last take's
commit, as a take does, per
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

## Feature worktrees

### The feature worktrees lie under the common directory, beside the slots, and not in the harness's own worktree directory `##feature-worktrees-under-the-common-directory`

Feature worktrees lie at `<common>/klarch/features/<name>`, under the directory
`design@worktree-pool@pool-location` gives the pool, so one computation of `<common>` places both,
and a take run in a feature worktree leases a slot of the one pool.

The nearest rival is the harness's own directory, `path@agent-config@worktrees/`, where Claude
Code's `--worktree` makes a worktree on a branch `worktree-<name>`, per
`path@agent-skills@docs/grounding/claude-code-worktrees.md`. It costs an ignore rule in every
project that lacks one, the ground on which a pool in a directory of the project's tree lost,
a location computed apart from the pool's, and, for a worktree `--worktree` makes, a prefix on every
branch; the owner reported that a project that uses Claude Code likely ignores the harness's
directory already, which lowers the first cost and leaves the two others. The location chosen costs
none of them, and a session reaches it by a `cd`, per `design@agent-skills@session-moves-in-by-cd`,
where `EnterWorktree` asked the owner's approval at each entry outside the harness's directory. A directory outside the checkout loses on the permission
prompts the harness may raise there, as `design@worktree-pool@pool-location` says of the pool, and
on the session's `cd`, which reverts at the next call outside the session's working directories,
measured, per `path@agent-skills@docs/grounding/claude-code-worktrees.md`.

Its other cost, accepted over a location outside the main checkout, which loses on the permission
prompts above: a cargo run in a feature worktree reads the main checkout's Cargo configuration files, so a key the branch removes from its own is restored for its gates, per
`design@agent-skills@cargo-configuration-outside-the-pool`, which the blocking CI, run from a clean
checkout, still catches. `git log --oneline main -- .cargo/config.toml` counts the commits of this
repository that change that file; the more there are, the more branches meet the cost. The session
ranked the prompts avoided above that cost, which no goal ranks.

**Relies on:**

- `design@worktree-pool@pool-location`
- `design@agent-skills@session-moves-in-by-cd`

### `klarch worktree feature` makes a feature worktree on a new branch `##feature-worktree-verb`

`klarch worktree feature <branch> [--at <commit>]` makes a linked worktree at
`<common>/klarch/features/<name>`, per `design@worktree-pool@feature-worktrees-under-the-common-directory`,
`<name>` the branch with each `/` written `+`, on a new branch `<branch>` at `--at`, or at HEAD of
the worktree it runs in. It refuses, exit 2, since the command cannot run on those arguments, per
`principle@exit-code-ladder`, as `take`'s refusals before its first write are: a name
`git check-ref-format --branch` refuses, asked before any path is computed from it, so no name
reaches outside `features/`; the branch `@`, whose directory git fails to add after it has made the
branch, measured with git 2.53.0 by `git worktree add -b x -- <dir>/@ HEAD` in a scratch repository,
which exited 255 with `refs/heads/x` made; `GIT_INDEX_FILE` set, under which the new worktree's checkout
would run against another index; a `target/` no rule ignores in the worktree it runs in; an `--at`
that names no commit; a branch that exists; a path that exists. Each refusal but the last comes
before any write. The last is found by the exclusive create of the worktree's directory, after the
pool's own directory `<common>/klarch/features/` is created where it is missing. It then runs
`git worktree add -b`; what a run that fails from there removes is
`design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`. It prints the absolute path alone on its
first line, which the installed text has an agent act on, then `branch <branch> at commit <sha>`;
both lines are internal, per `design@knowledge-architect@printed-output-internal-unless-named`. No other verb
reads `features/`: a feature worktree holds no lease, no slot state and no take record.

It serves `goal@tasks-a-tool-does-better-are-the-tool-s`: the tool took in the creation of feature
worktrees on the owner's word. The nearest rival states the two git commands in the installed text,
`git worktree add -b <branch>` under the path `git rev-parse --git-common-dir` gives; it loses
because every project's instructions would then hold a second copy of the pool's location, which a
later change of `design@worktree-pool@pool-location` breaks with no check reporting it.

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
  the main branch per `skill@knowledge-architect-setup@asks-of-a-project`, that is the main branch's
  head.
- **The refusal of an unignored `target/`**, asked in both worktrees: `git worktree remove` refuses a
  worktree holding an untracked file, so a build no rule ignores would block the removal.
- **No mode reads a harness's hook input**, per `design@worktree-pool@feature-worktree-takes-no-hook-input`,
  and **the worktree builds in its own `target/`**, per
  `design@worktree-pool@feature-worktree-builds-in-its-own-target`.
- **No verb removes a feature worktree**: the session's exit does, per
  `design@agent-skills@feature-exit-in-plain-git`.


**Relies on:**

- `design@worktree-pool@feature-worktrees-under-the-common-directory`
- `principle@exit-code-ladder`

### A run of `klarch worktree feature` that it cannot complete leaves no worktree and no branch of its own, but a branch that has moved `##a-failed-feature-run-leaves-nothing-of-its-own`

Where git refuses the `git worktree add -b` of `design@worktree-pool@feature-worktree-verb`, the run
removes the worktree's directory it created, still empty. Three failures
come after git made the worktree and the branch: git failing after its checkout, as a failing
`post-checkout` hook makes it, measured with git 2.53.0 and taken again by the test
`a_failure_of_git_after_it_made_the_worktree_removes_it_with_its_branch` of
`path@worktree-pool@src/feature.rs`; a `target/` no rule ignores in the new
worktree, at its commit, which an `--at` commit or a rule held uncommitted in the worktree it runs
in leaves unignored, and which git cannot tell before the checkout exists; and a stdout that cannot
be written. On each it removes the worktree, and the branch while it still points at the commit it
made it at, since a branch moved since then holds commits the run did not write, per
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`; it exits 2, and names anything a
removal left. The rival, keeping what git made and
naming it in the error, loses: the next run under the same name is refused by the branch and the
path it left, and a session would then need `git worktree remove` and `git branch -D`, which the
installed text gives it only for a branch that has landed.

**Relies on:**

- `principle@a-tool-s-writes-lose-nothing-the-project-wrote`

### `klarch worktree feature` reads no harness's worktree hook input `##feature-worktree-takes-no-hook-input`

The verb has no mode that reads the JSON of Claude Code's `WorktreeCreate` hook on stdin, which would
make the feature worktree of a session the harness spawns in a worktree of its own:
`rejected@worktree-pool@feature-hook-mode`. The owner reported that, with remote control, the owner
would probably not use the harness's automatic worktrees, and that the owner or another target
project could want to use its spawn mode later; no
project is known to use it, and a project that comes to use it reopens this head.

### A feature worktree builds in its own `target/`, which nothing seeds `##feature-worktree-builds-in-its-own-target`

Each feature worktree builds in its own `target/`, from cold at the branch's first build. One cold
build per branch is small next to the usually 10 to 15 cold builds per branch that reviews needed before the
pool, as the owner reported. A target seeded from a slot loses: a build is tied to its checkout,
per `design@knowledge-architect@a-build-is-tied-to-its-checkout`, so the seeded build rebuilds. A
slot reserved for the branch loses too: it would add to the pool a lease held for a branch's life, a second kind of lease that `take`,
`release`, `list` and `prune` would each tell from a reviewer's, to save that one cold build, while
a slot is reset by its next take, per `design@agent-skills@branch-work-takes-no-slot`. Its cost: a
user-level `CARGO_TARGET_DIR` sends every feature worktree's builds to one directory, as
`design@agent-skills@target-dir-sentence` says of slots; the rival, an instruction at each build to
set the target directory, loses: the session ranked one build command in every checkout above
keeping the builds of a user who sets that variable apart, which no goal ranks.

**Relies on:**

- `design@knowledge-architect@a-build-is-tied-to-its-checkout`
- `design@agent-skills@branch-work-takes-no-slot`

### The pool's files carry no format version `##pool-holds-no-format-version`

No file of the pool states the version of the format it was written in, and no binary checks one,
though binaries of two versions of knowledge-architect may act on one pool at once, as sessions
running in their own feature worktrees, each with the binary its branch builds, do. A binary that
cannot read a file of the pool degrades to a skip: a slot state or a take record it cannot read
counts as missing, so `take` skips the slot wherever its HEAD reaches a commit no ref reaches, as
the comment of `path@worktree-pool@src/unrecorded.rs` says, per
`design@worktree-pool@take-resets-slot`; a lease whose text it cannot parse reads as held by another
tool, which no take resets. The nearest rival writes a version into the pool and has every binary
check it; it loses because the behaviour above costs at most a skipped slot, never a commit and
never a lease.

**Relies on:**

- `design@worktree-pool@take-resets-slot`
