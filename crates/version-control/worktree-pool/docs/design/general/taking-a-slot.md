# Taking a slot

## A take reclaims a released slot whole, once it has established that the pool owns it and no one uses it `subject:take-resets-slot`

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

A slot that is on a branch, or whose registration or ownership cannot be verified, is set aside
before any of this, with its reason. The other verbs do the same: `list` shows it as unusable,
`release` still ends its lease where Git can read it, and `prune` leaves it alone. One agent that
switched its slot to a branch once stopped every verb for everyone, `release --force` included.

While someone holds the slot, the reason tells others to leave it alone. In a trial another agent
detached it as advised, and the holder's next commit reached no branch.

Where the directory of a leased slot was deleted by hand, nothing can end its lease. The reason
gives the Git command that forgets it. Until then a take that needs a new slot fails on that number.
A take released meanwhile gets no release time, so `prune` counts its age from the take itself.

The nearest rival keeps the earlier policy, a skip of every slot whose index hides entries, whose
tracked files differ from HEAD, or that holds a mutation record or a commit no ref reaches past its
last take's commit. It loses to the release contract, per
`design@worktree-pool@release-relinquishes-the-slot`. A rival that reclaims a directory by its age
or its location loses too: neither establishes that the pool owns it or that no one uses it.

- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`
- `relies-on` `design@worktree-pool@slot-lease`
- `relies-on` `design@mutate@record-lives-in-the-git-directory`
- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

## A take deletes, in each slot it reclaims, every untracked and ignored path but the slot's assigned target directory `subject:take-deletes-unignored-untracked-files`

After the reset and the second ignore question, a take runs `clean_slot` of the `git` library in
the slot: `git clean -ffdx` over the whole worktree, with the assigned target directory as its one
exclusion, per `design@worktree-pool@clean-keeps-ignored-paths`. `-x` reaches ignored files and the
second `-f` reaches nested repositories, so no experiment's output survives to the next lease. The
clean keeps the library's protections: the per-user ignore file pinned away, per
`design@git@per-user-ignore-file-pinned`, and the variables that change how git reads a pathspec
removed for it. The library then lists what remains untracked or ignored, and the take refuses the
slot where anything but the target directory is left, per `design@worktree-pool@take-resets-slot`.

The bytes it deletes are those a release relinquished, per
`design@worktree-pool@release-relinquishes-the-slot`. A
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

- `relies-on` `design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`
- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`
- `relies-on` `design@worktree-pool@take-resets-slot`

## The take's reclamation runs with no word of the owner `subject:clean-needs-no-owner-word`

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

- `relies-on` `design@worktree-pool@release-relinquishes-the-slot`

## The take's clean keeps one ignored path, the target directory its lease assigns `subject:clean-keeps-ignored-paths`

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

- `relies-on` `design@worktree-pool@take-output`
- `relies-on` `design@worktree-pool@take-deletes-unignored-untracked-files`

## A take refuses a slot whose `target/` the project's ignore rules, or the clone's exclude file, do not ignore `subject:clean-under-the-pin`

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

- `relies-on` `design@git@per-user-ignore-file-pinned`
- `relies-on` `design@knowledge-architect@ask-by-reliance`
- `relies-on` `design@knowledge-architect@ask-checked-where-cheaper`

## A take prints a build job count per slot: the machine's parallelism divided by the number of agents, at least 1 `subject:build-jobs-bound`

For a take of N agents, a take prints for each slot a job count, the machine's available
parallelism divided by N, at least 1, which the caller can use as `CARGO_BUILD_JOBS`.
Slots that persist make the count less needed and not unneeded: a new slot's first build, or a
change to a crate every other crate depends on, rebuilds most of the project in every slot of the
take at once.

The nearest rival prints no count and leaves each build at Cargo's default. In the instance the
review investigation described in `design@worktree-pool@slot-persistence` examined, eleven cold builds at Cargo's default
job count ran a machine of 30 GB of memory and 32 logical CPUs, 16 physical cores as the owner reported, out of
memory, and finished after a restart
with `CARGO_BUILD_JOBS=3` each; the owner reported that other processes of the owner's ran during
the first attempt and were stopped before the second, so the count alone is not shown to have
prevented the failure.

The parallelism divided is the count of logical CPUs that `std::thread::available_parallelism`
returns, the count Cargo's own default job count takes. The rival divides the physical cores: Rust's
standard library gives no count of them, and the bound shares among N agents what one build at
Cargo's default would take, so it divides the count that default counts.

## `take` prints its take id and a line per agent, or one JSON object with `--json`, and `list --json` is one JSON object `subject:take-output`

The take prints a line with the take id, then one line per agent with its slot number, the slot's
path, the target, the scratch directory and the job count; with `--json`, one JSON object on stdout,
`{"take", "commit", "slots": [{"agent", "kind", "slot", "path", "target", "scratch", "jobs"}]}`,
which a saved workflow takes whole as its arguments. `list --json` is one object with a `slots`
array and a `takes` array. A dispatcher can correlate the slots with their takes.

The nearest rival, one JSON object per slot, one per line, is no value a workflow's arguments, or
any reader that parses the output whole, take without joining the lines first.

## `take` prints every warning on stderr, in both modes `subject:warnings-on-stderr`

Every warning of `take`, a stale lease or a skipped slot, goes to stderr whether `--json` is given
or not, so
stdout stays one value, per `design@worktree-pool@take-output`, and a brief that copies it carries no
warning to its agent.

The nearest rival, warnings in the JSON, as a `warnings` field, would be carried to each agent by a
brief that copies stdout.

- `relies-on` `design@worktree-pool@take-output`
