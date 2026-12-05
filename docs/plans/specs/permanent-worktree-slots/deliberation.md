# The threads and arguments of the spec on permanent worktree slots

The rounds are those of the table in the status section of the spec's `README.md`. "The session"
is the agent of the discussion; "the reply to round n" is every message of the session between
round n and round n+1.

## Threads

### Slots persist between takes `##slot-persistence`

Proposed by the owner in round 1. Approved. Arguments: `argument@permanent-worktree-slots@arg-1`,
`argument@permanent-worktree-slots@arg-2`, `argument@permanent-worktree-slots@arg-5`,
`argument@permanent-worktree-slots@arg-6`. Shape: Decided design, "Slots persist between takes".
The owner agreed in round 2, arguing that the disk persistence holds is needed in any case, even if
only for the duration of a review, so persistence adds no cost and gains build time, probably more
for larger projects. Closed approved in the reply to round 5, once the search had run and found nothing
that defeats it; guarded by `acceptance@permanent-worktree-slots@reused-slot-builds-incrementally`.

### The pool sits under git's common directory `##pool-location`

The owner proposed `target/klarch-worktrees/` and preferred `.klarch/worktrees/`, with a checker
rule requiring its ignore rule, in round 1; the session proposed `<common>/klarch/worktrees/` in the
reply to round 1. Approved. Arguments: `argument@permanent-worktree-slots@arg-7`,
`argument@permanent-worktree-slots@arg-8`, `argument@permanent-worktree-slots@arg-9`. Shape: Decided
design, "The pool sits under git's common directory". The owner agreed in round 2 on the condition
that writing into `.git` has no unforeseen consequence; the session measured it in the reply to
round 2 and found nothing that sets the location apart from `.klarch/worktrees/`, beyond the costs
it listed. Closed approved in the reply to round 5.

### Slots are anonymous, and a kind is a preference `##slot-naming`

The owner proposed slots named by axis in round 1; the session proposed anonymous slots in the
reply to round 1. The owner proposed a separation into whole and partial builds in round 2; the
session answered with a kind word as a preference, not a partition, in the reply to round 2.
Approved. Arguments: `argument@permanent-worktree-slots@arg-10`,
`argument@permanent-worktree-slots@arg-11`, `argument@permanent-worktree-slots@arg-12`. Shape:
Decided design, "Slots are anonymous, and a kind is a preference". The owner agreed on the kind
preference in round 4. Closed approved in the reply to round 5.

### A lease is git's own lock file, created exclusively `##slot-lease`

The owner proposed a lock per slot in round 1; the session proposed git's `locked` file with an
exclusive create in the reply to round 1. Approved. Arguments:
`argument@permanent-worktree-slots@arg-4`, `argument@permanent-worktree-slots@arg-13`. Shape:
Decided design, "A lease is git's own lock file, created exclusively", with P2's clause added at
the premortem of the reply to round 6. The owner agreed in round 2. Closed approved in the reply to
round 5.

### `take` resets a slot: skip if it has tracked changes, detach, clean under the pin `##take-resets-slot`

The owner proposed in round 1 that taking a slot checks it holds no change, detaches it and
removes untracked files other than its `target/`; the session proposed the clean of untracked
files no ignore rule covers in the reply to round 1. Approved. Arguments:
`argument@permanent-worktree-slots@arg-4`, `argument@permanent-worktree-slots@arg-14`,
`argument@permanent-worktree-slots@arg-37`, `argument@permanent-worktree-slots@arg-39`,
`argument@permanent-worktree-slots@arg-44`. Shape: Decided design, "`take` resets a slot". The
owner agreed in round 2; the session amended it by
`thread@permanent-worktree-slots@clean-under-the-pin` in the reply to round 3, which the owner
agreed in round 4, and held it for Q1 in the reply to round 5; closed approved on the owner's word
of round 7, after the owner ruled Q1 (a) in round 6. The bytes its clean deletes are the fourth
kind of `principle@a-tool-s-writes-lose-nothing-the-project-wrote` as amended by
`thread@permanent-worktree-slots@slot-as-scratch-worktree`, Q3, ruled after the review of this
spec.

### The installed text keeps the `CARGO_TARGET_DIR` sentence, and `take` prints the path `##target-dir-sentence`

The owner proposed dropping the sentence in round 1; the session argued to keep it in the reply to
round 1. Approved. Arguments: `argument@permanent-worktree-slots@arg-15`,
`argument@permanent-worktree-slots@arg-16`. Shape: Decided design, "The installed text keeps the
`CARGO_TARGET_DIR` sentence". The owner asked in round 2 whether such a setting is a defect of the
user's environment, whether people use it, and whether it prevents working on more than one
project; the session answered in the reply to round 2; the owner agreed to keep it in round 3.
Closed approved in the reply to round 5.

### One scratch directory per agent of a take, which `take` never deletes `##scratch-in-command`

Proposed by the session in the reply to round 1, from the closed issue's request that the command
also make the scratch directories: `take --scratch <root>`. The owner proposed the scratch beside
the worktree in round 2, noting it might then get no automatic cleanup and would be easier to find;
the session adopted it in the reply to round 2, emptied by the slot's next take; the owner agreed
in round 3. Reopened in the reply to round 5 by a material finding of the search,
`argument@permanent-worktree-slots@arg-20`: one scratch directory per take, which `take` never
deletes. The owner agreed in round 6, and remarked that slots named per reviewer let one know whose
scratch directory it is, with no risk of overlap, while doubting that this defeats the chosen
shape; the session answered with the scratch named per agent within a take in the reply to round
6. Arguments: `argument@permanent-worktree-slots@arg-17`, `argument@permanent-worktree-slots@arg-18`,
`argument@permanent-worktree-slots@arg-19`, `argument@permanent-worktree-slots@arg-20`,
`argument@permanent-worktree-slots@arg-21`, `argument@permanent-worktree-slots@arg-22`. Shape:
Decided design, "One scratch directory per agent of a take". Closed approved on the owner's word of
round 7.

### Every agent that reads or writes in a worktree takes a slot; durable branch work does not `##slot-users`

The owner suggested in round 1 that the proposal might hold for every subagent that works in a
worktree; the session proposed every subagent the review invariant gives a worktree in the reply to
round 1, and the owner agreed in round 2. The owner widened it in round 6 to every time an agent
reads or writes in a worktree, scratch and throwaway work included; the session stated the limit of
durable branch work in the reply to round 6. Arguments: `argument@permanent-worktree-slots@arg-23`,
`argument@permanent-worktree-slots@arg-24`, `argument@permanent-worktree-slots@arg-25`. Shape:
Decided design, "Every agent that reads or writes in a worktree takes a slot". Closed approved on
the owner's word of round 7.

### `list` shows each slot, and `prune` removes free slots unused for a number of days `##slot-pruning`

The owner proposed in round 1 a command or an automatic task that prunes slots unused for some
time; the session proposed `list` and `prune --unused-for` in the reply to round 1, with nothing
automatic. Approved. Arguments: `argument@permanent-worktree-slots@arg-26`. Shape: Decided design,
"`list` shows each slot". The owner agreed in round 2. Closed approved in the reply to round 5.

### `take` prints a build job count per slot `##build-jobs-bound`

Proposed by the session in the reply to round 1, from the closed issue's request to bound the
build jobs, as its least settled thread. Approved. Arguments:
`argument@permanent-worktree-slots@arg-27`, `argument@permanent-worktree-slots@arg-28`,
`argument@permanent-worktree-slots@arg-29`. Shape: Decided design, "`take` prints a build job count
per slot". The owner agreed in round 2, judging that permanent worktrees mostly solve it. Closed
approved in the reply to round 5.

### One command, then the briefs or a workflow's `args`; the dispatching session never enters a slot `##dispatch-shape`

Proposed by the session in the reply to round 1, answering the owner's question of round 1 on
whether a workflow can run commands or choose paths on disk. Approved. Arguments:
`argument@permanent-worktree-slots@arg-3`, `argument@permanent-worktree-slots@arg-9`,
`argument@permanent-worktree-slots@arg-30`, `argument@permanent-worktree-slots@arg-31`,
`argument@permanent-worktree-slots@arg-41`. Shape: Decided design, "One command, then the briefs or
a workflow's `args`". The owner agreed in round 2. The session added the clause that the
dispatching session never enters a slot in the reply to round 3, and, from the search, the audit
run's setup agent running `take` in the reply to round 5, where it closed approved.

### The pool is a Component of its own, `worktree-pool`, on `git` alone; the command is `klarch worktree` `##pool-component`

Proposed by the session in the reply to round 3, from the scout's report. Approved. Arguments:
`argument@permanent-worktree-slots@arg-32`, `argument@permanent-worktree-slots@arg-33`,
`argument@permanent-worktree-slots@arg-34`. Shape: Decided design, "The pool is a Component of its
own". The owner agreed in round 4 and proposed the name `worktrees`; the session kept that name and
made the command `klarch worktrees` in the reply to round 4; the owner chose `worktree-pool` and
`klarch worktree` in round 5, a choice between two shapes that both meet every criterion, which no
goal ranks. Closed approved in the reply to round 5.

### `git.rs` is split before the work, and `Invocation` stays the one owner of the process `##git-rs-split`

Proposed by the session in the reply to round 3, from the scout's report and
`git-rs-is-past-one-read`, an issue this spec's branch closes. Approved. Arguments: `argument@permanent-worktree-slots@arg-32`,
`argument@permanent-worktree-slots@arg-35`. Shape: Decided design, "`git.rs` is split before the
work". The owner agreed in round 4. Closed approved in the reply to round 5, the search grading
`git-is-asked-through-one-module`, renamed `design@git@git-is-asked-through-invocation`, and `design@knowledge-architect@git-crate` as
conflicting, answered by their rewrite at the harvest.

### Locking a worktree is a function of the `git` library though it runs no git command `##lease-file-owner`

Proposed by the session in the reply to round 3, from the scout's report. Approved. Arguments:
`argument@permanent-worktree-slots@arg-36`, `argument@permanent-worktree-slots@arg-42`. Shape:
Decided design, "Locking a worktree is a function of the `git` library" and "The worktree
operations are the `git` library's, and refuse `GIT_INDEX_FILE`". The owner agreed in round 4.
Closed approved in the reply to round 5, with the refusal of `GIT_INDEX_FILE` the session decided
there from a searcher's point.

### The clean runs under the pin, and `take` refuses a slot whose target the project's rules do not ignore `##clean-under-the-pin`

Proposed by the session in the reply to round 3, from the scout's point outside its task, as a
correction to `thread@permanent-worktree-slots@take-resets-slot`. Approved. Arguments:
`argument@permanent-worktree-slots@arg-37`, `argument@permanent-worktree-slots@arg-43`. Shape:
Decided design, "The clean runs under the pin". The owner agreed in round 4. Closed approved in the
reply to round 5, its wording corrected there for the clone's `.git/info/exclude`.

### A slot is a scratch worktree: removed, or reset by the next `take`, once the test is done, and what an earlier lease left in it is no byte the project wrote `##slot-as-scratch-worktree`

Opened by the session in the reply to round 5, from the search's verdict on
`design@knowledge-architect@scratch-worktree-outside-git-rules`, as Q1, with (a) its default.
Approved. Arguments: `argument@permanent-worktree-slots@arg-39`,
`argument@permanent-worktree-slots@arg-24`, `argument@permanent-worktree-slots@arg-44`. Shape:
Decided design, "A slot is a scratch worktree". The scope of the head is the owner's; the owner
ruled (a) in round 6, preferring to reuse a permanent worktree for scratch and throwaway work too,
so that the pool serves every time an agent needs a worktree.

The checkpoint of the reply to round 6 marked `principle@a-tool-s-writes-lose-nothing-the-project-wrote`
as met by this thread, which was false as the principle stood: it exempts three kinds of byte
(installed paths, the generated list, what the run itself wrote), and `take`'s `git clean -fd`
deletes untracked files written in a slot under an earlier lease, which are none of the three. The
review of this spec held it, and the session put it to the owner, after the review, as Q3, a
contradiction with the premise of Q1 (a): (A), the session's recommendation, amends the principle
with a fourth kind; (B) keeps the principle and has `take` skip a slot that holds untracked files
no rule ignores, `argument@permanent-worktree-slots@arg-44`. The owner chose (A), the session's
recommendation, after the review: the session's ranking of the costs, which the owner approved; the
ground is the argument and the cost weighed. Q1 (a) stands with its premise corrected. Closed
approved.

### `worktree-pool` holds a fourth copy of the writer `##writer-copy-count`

Opened by the session in the reply to round 5, from the search's verdict on
`design@knowledge-architect@a-copy-of-the-writer-per-crate`, as Q2, a fork, with a fourth copy its
default. Approved. Arguments: `argument@permanent-worktree-slots@arg-40`. Shape: Decided design,
"`worktree-pool` holds a fourth copy of the writer". The owner approved the session's default in
round 6, which leaves the ranking the session's.

## Arguments

### The proposal: permanent worktrees for the subagents, shipped by the checker `##arg-1`

Round 1, the owner, pasted. Threads: `thread@permanent-worktree-slots@slot-persistence`,
`thread@permanent-worktree-slots@pool-location`, `thread@permanent-worktree-slots@slot-naming`,
`thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@take-resets-slot`,
`thread@permanent-worktree-slots@target-dir-sentence`, `thread@permanent-worktree-slots@slot-pruning`,
`thread@permanent-worktree-slots@slot-users`. The owner reported that building another project of
the owner's from scratch is getting heavy, and proposed a fixed path per reviewer so that each
worktree keeps its `target/` between reviews and builds incrementally; a pool under an ignored
path, with a preference for a sibling ignored directory that a checker rule requires to be ignored,
since `cargo clean` deletes a pool under `target/`; commands of the checker to take a slot at a
commit and give it back; a lock per slot; a disk cost of about 200 MB per slot for a reviewer that
builds only the checker, which the owner reported measured in that project; perhaps a command or an
automatic task to prune unused slots; and that the proposal might hold for every subagent that
works in a worktree. The owner asked whether a saved workflow can run commands or choose paths on
disk.

### The task is already recorded, with its instances `##arg-2`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-persistence`,
`thread@permanent-worktree-slots@build-jobs-bound`. Key words: "This task is already in the record";
"about ten sessions made worktrees by hand with shell loops; reviewers built cold at 0.7 to 2.3 GB
each; one batch hit a tmpfs quota; one batch ran out of memory with 11 parallel builds; 32 GB of
builds were left in scratch." The closed issue's closing shape removes the worktrees, which the
owner's proposal changes.

### A saved workflow runs no command; a script can compute paths from its `args` `##arg-3`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@dispatch-shape`. Key
words: "A workflow script cannot run a command or touch the disk", quoting the authoring reference
"No filesystem or Node.js API access" through `design@agent-skills@workflow-runs-the-worklist`;
"A script can compute paths from its `args`, though: the audit workflows already do
`at(args.worktrees, 'application-' + label)`. So the realistic shape is your 'worst case': one
`klarch` command, run by the session or by the workflow's first agent step, then one workflow
call."

### Measurements of git's worktree commands in a scratch repository `##arg-4`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@pool-location`,
`thread@permanent-worktree-slots@slot-lease`, `thread@permanent-worktree-slots@take-resets-slot`.
Key words: "`git worktree add --detach .git/klarch/slot1 HEAD` works. The main checkout's
`git status` then shows nothing"; "`git worktree lock --reason s2` on a slot that is already locked
fails with `fatal: ... already locked, reason: s1`, exit 128"; "With the project's ignore rules,
which ignore `target/`, a plain `git clean -fd` keeps it"; "`git status --ignored` lists only
`target/` and `CLAUDE.local.md` as ignored."

### The rival rebuilds cold at every review `##arg-5`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-persistence`. Key
words: "The rival costs one cold build per reviewer per review. `rejected@mutate@worktree-holds-the-mutation`
already turned on exactly that cost. Persistence costs disk, which #slot-pruning handles."

### Persistence adds no disk the rival does not spend `##arg-6`

Round 2, the owner. Threads: `thread@permanent-worktree-slots@slot-persistence`. The owner argued
that the disk persistence holds is needed in any case, even if only temporarily, so persistence
adds no cost, gains build time, and probably gains more in larger projects.

### Four locations for the pool, and the one under `.git/` `##arg-7`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@pool-location`. Key
words: "(a) `target/klarch-worktrees/<slot>` lost at `cargo clean`; stale records until
`git worktree prune`"; "(b) `.klarch/worktrees/<slot>` survives; needs an ignore rule, and a new
checker rule to require it"; "(c) `.git/klarch/worktrees/<slot>` survives `cargo clean`; git never
walks .git, so no ignore rule and no checker rule"; "(d) outside the working directory, so the
harness may ask for permission at each agent action"; "It removes your proposed checker rule,
which only exists to make (b) safe."

### A slot under `.git/` measured: git, cargo and a dispatched agent `##arg-8`

The reply to round 2, the session, answering the owner's condition of round 2. Threads:
`thread@permanent-worktree-slots@pool-location`. Key words: "git treats the slot as an ordinary
worktree. `rev-parse --show-toplevel` gives the slot, and `--is-inside-git-dir` gives `false`";
"`git gc`, `git worktree prune` and `git fsck` leave the slot and its record alone"; "`cargo build`
works inside the slot"; the probe: "Bash (`cargo build -p knowledge-architect-git`), Edit (a change
and its revert) and Read were all allowed"; "The Write tool refused `probe-scratch/report.md` with
'Subagents should return findings as text, not write report files'. That is the harness's rule for
a subagent's `.md` report, not a refusal of the path"; the costs of (c): the hidden disk, which
`list` answers; a copy of the repository copies the slots, as it copies `target/`; a moved
repository breaks the records, as at any location, which `git worktree repair` fixes; "Not
measured: Windows and macOS. The paths are no longer than the current ones: `.git\klarch\worktrees\3`
is 23 characters, against 24 for `.claude\worktrees\audit1`."

### The harness lists the skills again for a session whose shell enters a slot `##arg-9`

The reply to round 2, the session. Threads: `thread@permanent-worktree-slots@pool-location`,
`thread@permanent-worktree-slots@dispatch-shape`. Key words: "When my own shell went into the
probe slot, the harness moved this session's working directory there. It then listed every skill a
second time, scoped to `.git/klarch/worktrees/probe/`"; "any slot inside the project tree triggers
it"; "The main session never needs to enter a slot."

### Anonymous slots against slots named by axis `##arg-10`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-naming`. Key
words: "A warm `target/` is equally useful to any axis. Axis names make two sessions compete for the
same slot name. They also keep one warm `target/` per axis name ever used, so more disk. Anonymous
slots let the pool size equal the peak number of concurrent reviewers."

### Whole builds and partial builds `##arg-11`

Round 2, the owner. Threads: `thread@permanent-worktree-slots@slot-naming`. The owner argued that
the adversarial reviewers build the whole project while others might build only the checker, and
proposed a separation into whole and partial builds.

### A kind as a preference, not a partition `##arg-12`

The reply to round 2, the session. Threads: `thread@permanent-worktree-slots@slot-naming`. Key
words: "Cargo shares the dependencies' artifacts between a partial build and a full one";
"`take --kind full` prefers a free slot whose last kind was `full`, and otherwise takes any free slot";
the rival fixed classes "loses on two points. First, the kind words belong to each project
('engine' in thaum, 'checker' here) … Second, a partition creates a cold slot when every slot of
one kind is leased while slots of the other kind are free"; "once one full build has run in a
partial slot, that slot uses as much disk as a full slot."

### The lease as an exclusive create of git's lock file `##arg-13`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-lease`. Key
words: "`take` creates git's own lock file, `$GIT_COMMON_DIR/worktrees/<id>/locked`, with an
exclusive create. `git worktree lock` checks first and writes after, with a race window in
between. git honours that file, so `git worktree remove` and `prune` refuse a slot in use without
`--force`"; "`take` skips leased slots and makes a new one. `list` shows each lease with its holder
and age, and `release --force` frees one. No timeout steals a lease."

### The reset keeps every ignored path `##arg-14`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@take-resets-slot`. Key
words: "it keeps every ignored path, so it never needs to know the target directory's name, which
`build.target-dir` can change. The rival, `-x` with `target` excluded, wipes ignored build inputs,
but it must read the cargo configuration."

### Is a shared target directory a defect of the user's environment? `##arg-15`

Round 2, the owner. Threads: `thread@permanent-worktree-slots@target-dir-sentence`. The owner
judged it likely an environmental defect of the user, and asked whether people use such options
and whether one would prevent working on more than a single project.

### A shared target directory works until its user runs worktrees `##arg-16`

The reply to round 1 and the reply to round 2, the session. Threads:
`thread@permanent-worktree-slots@target-dir-sentence`. Key words, reply to round 1: "A user-level
`CARGO_TARGET_DIR` or `build.target-dir` in `~/.cargo/config.toml` still sends every slot's build
to one shared directory. That is the failure the sentence exists to prevent." Reply to round 2: "it
is a setting Cargo documents"; "different projects can share one target directory. That comes from
my knowledge of Cargo; I did not measure it here. What fails is two checkouts of the *same*
project"; "Keep the sentence: one `export CARGO_TARGET_DIR=<path>` line"; "Drop it: in a project
whose builds are not tied to their checkout, the live checkout silently runs a reviewer's build.
That is a wrong verdict that no check reports"; on sccache, "from what I know of sccache, not
measured here, it does not cache incremental compilation."

### Scratch directories belong to one review `##arg-17`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@scratch-in-command`.
Key words: "Scratch directories belong to one review, because the reports stay until their
outcomes. Slots are reused. My default: `take --scratch <root>` creates `<root>/<slot>/` … The
command never deletes a scratch directory."

### The scratch beside the worktree `##arg-18`

Round 2, the owner. Threads: `thread@permanent-worktree-slots@scratch-in-command`. The owner
proposed putting the scratch directory beside the worktree, simpler, perhaps without automatic
cleanup, and easier to find later.

### The scratch beside the slot, emptied by its next take `##arg-19`

The reply to round 2, the session. Threads: `thread@permanent-worktree-slots@scratch-in-command`.
Key words: "Path: `.git/klarch/scratch/<slot>/`, kept outside the worktree so that `git clean -fd`
never touches it"; "Cleanup: the next `take` of that slot empties it"; "`release` comes only once
every finding has its outcome." Defeated by `argument@permanent-worktree-slots@arg-20`.

### Emptying the scratch at the next take deletes a workflow's only copy of its reports `##arg-20`

The reply to round 5, the session, from the search's verdict `worsens` on
`issue@agent-skills@a-review-run-by-a-workflow-keeps-no-report-in-the-transcript`. Threads:
`thread@permanent-worktree-slots@scratch-in-command`. Key words: "When a workflow runs the review,
its reports are not in the session's transcript, so the scratch file is their only copy. Emptying
it at the next `take` deletes that copy. The next `take` can come from another session, at any time
after `release`"; "one scratch directory per take … `take` never deletes anything.
`prune --unused-for <days>` removes old take directories."

### Named slots told whose scratch a directory is `##arg-21`

Round 6, the owner. Threads: `thread@permanent-worktree-slots@scratch-in-command`,
`thread@permanent-worktree-slots@slot-naming`. The owner argued that slots named per reviewer let
one know whose scratch directory it is, with no risk of overlap, the transcript reviewer having its
own, while doubting it is enough to defeat the chosen shape.

### The scratch named per agent within a take `##arg-22`

The reply to round 6, the session. Threads: `thread@permanent-worktree-slots@scratch-in-command`.
Key words: "Name the *scratch* by reviewer, and keep the *slots* anonymous"; "One take is one
batch, such as one review. All its reports sit in one directory, each under the agent's name, and
`take` refuses a name given twice"; "Named slots still lose on their own costs: two sessions
compete for `adversarial-1`, and every name ever used keeps its own warm `target/`."

### Who uses slots `##arg-23`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-users`. Key
words: "Every subagent that the invariant gives a worktree uses them: reviewers, auditors (the
audit workflows' `args.worktrees`) and the adversarial reviewer. Not covered: the harness's own
`isolation: \"worktree\"` … Agents that only read get no slot, as today."

### The pool serves every worktree an agent needs `##arg-24`

Round 6, the owner. Threads: `thread@permanent-worktree-slots@slot-users`,
`thread@permanent-worktree-slots@slot-as-scratch-worktree`. The owner ruled Q1 (a), preferring to
reuse a permanent worktree for scratch and throwaway work too: the point is to use the pool every
time an agent needs to read or write in a worktree, mostly to save build time, and it also saves
actions and choices of the orchestrating session.

### The widening, and its limit at durable branch work `##arg-25`

The reply to round 6, the session. Threads: `thread@permanent-worktree-slots@slot-users`. Key
words: "The texts that tell a session to make a worktree then all name `klarch worktree take`,
including 'to test a previous state of the project' in this repository's `instructions@git-workflow`.
One limit remains: durable branch work, where commits are made, stays out of slots. A slot is
detached, and `take` resets it."

### Pruning by command, nothing automatic `##arg-26`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@slot-pruning`. Key
words: "`klarch worktree list` shows each slot's lease, last take and `target/` size.
`klarch worktree prune --unused-for <days>` removes free slots. Nothing runs automatically. A stale
slot costs disk only, which `list` shows."

### The build jobs a batch may run `##arg-27`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@build-jobs-bound`. Key
words: "the issue also asks the command to bound concurrent builds, because of the out-of-memory
restart with 11 builds on 32 cores. One option is for `take` to print a per-slot
`CARGO_BUILD_JOBS` value of `nproc / N`."

### Permanent worktrees mostly solve the job count `##arg-28`

Round 2, the owner. Threads: `thread@permanent-worktree-slots@build-jobs-bound`. The owner agreed,
judging that permanent worktrees mostly solve it.

### A new slot or a change to a shared crate still rebuilds in every slot `##arg-29`

The reply to round 2, the session. Threads: `thread@permanent-worktree-slots@build-jobs-bound`. Key
words: "Persistence makes it less needed but not unneeded: a new slot's first build, or a change to
a crate that everything depends on, still rebuilds most of the project in all N slots at once."

### The dispatch as one command, then briefs or a workflow `##arg-30`

The reply to round 1, the session. Threads: `thread@permanent-worktree-slots@dispatch-shape`. Key
words: "`klarch worktree take --at <commit> --count 7 --scratch <session-scratch>/review --json`";
"one brief per agent, with those paths"; "`klarch worktree release 3 4 5 ...` once every finding
has its outcome"; "A future review workflow takes the JSON as `args`, or runs `take` as its first
agent step."

### The doubled skill listing stays after the slot is removed `##arg-31`

The reply to round 3, the session. Threads: `thread@permanent-worktree-slots@dispatch-shape`. Key
words: "The skill listing the harness just sent still offers `.git/klarch/worktrees/probe:<skill>`
copies of every skill, scoped to a directory that no longer exists. So once the main session
touches a slot, its skill listing stays doubled for the rest of the session"; "The installed text
should therefore tell the dispatching session never to `cd` into a slot or edit files there.
Reading the reports in the scratch directory beside the slot is outside the worktree."

### The scout: no Component covers the pool, the git operations are `git`'s, and `git.rs` is past one read `##arg-32`

The reply to round 3, the session, relaying and checking the scout's report. Threads:
`thread@permanent-worktree-slots@pool-component`, `thread@permanent-worktree-slots@git-rs-split`.
Key words: "No existing Component's purpose covers the slot pool's logic"; "`git` is excluded by
`principle@an-operation-in-git-s-terms-is-the-library-s`: 'the library holds no function that
chooses…'"; "A tool outside that crate can't even read git's exit code today, because
`Invocation::code` is `pub(crate)`"; that `path@elsewhere@crates/git/src/git.rs` "is 2148 lines, too long for one read";
"The draft's list of texts was incomplete. The routing, standing-state and spec-first agents and the
project-audit skill also tell a session to use a worktree."

### A Component of its own, not shared with the history tasks `##arg-33`

The reply to round 3, the session. Threads: `thread@permanent-worktree-slots@pool-component`. Key
words: "The slot pool's decisions go in a new Component, a published crate that depends only on
`git`; `cli` declares the commands"; "'The git tasks a session runs' is a list of tasks, not one
purpose. A history edit and a worktree pool share no design: no type, no invariant, no failure
mode. The precedent for my shape is `transcript`."

### The name of the Component and of the command `##arg-34`

The reply to round 4, the session, on the owner's proposal of round 4, `worktrees`. Threads:
`thread@permanent-worktree-slots@pool-component`. Key words: "the directory is named by what it
does, no other anchor uses the name"; "The rival is `worktree-pool`. Its one advantage is that it
separates the pool from the worktree operations that stay in `git`"; "I'd make the command match
the crate, `klarch worktrees take|release|list|prune`, since the `transcript` crate and the
`transcript` command share one word." The owner chose `worktree-pool` and `klarch worktree` in
round 5; the session recorded, in the reply to round 5, that the cost is a crate and a command
that share no one word.

### The split keeps one owner of the process `##arg-35`

The reply to round 3, the session. Threads: `thread@permanent-worktree-slots@git-rs-split`. Key
words: "split `git.rs` so that `Invocation`, which runs the git process and sets its environment,
stays the single owner of the process. The operations move to modules by domain"; "The rival is no
split, the decision three earlier works made. Those works mostly replaced one call per site. This
one adds a whole group of write operations, so a new module holds them without hiding any edit."
In the reply to round 5: "'Auditable in one read' already fails today, since the file is too long
for one read, so the split loses nothing that exists now."

### An operation in git's terms with zero git commands is still the library's `##arg-36`

The reply to round 3, the session. Threads: `thread@permanent-worktree-slots@lease-file-owner`. Key
words: "The `git` head speaks only of git invocations, so it doesn't settle whether the library
owns this write. The principle settles it: the operation is stated in git's terms ('lock this
worktree'), 'however many git commands it takes', zero included"; "The rival, the pool's crate
writing into `.git/` itself, puts knowledge of git's file formats outside the library."

### The pin makes a clean through the library delete a target only the global excludes ignore `##arg-37`

The reply to round 3, the session, from the scout's point outside its task. Threads:
`thread@permanent-worktree-slots@clean-under-the-pin`, `thread@permanent-worktree-slots@take-resets-slot`.
Key words: "Every git call the library makes runs with `core.excludesFile=/dev/null` … So a
`git clean -fd` through the library deletes a `target/` that only your *global* excludes file ignores,
and wipes the warm build at every `take`"; "keep the pin. `take` refuses a slot whose target path
the project's own ignore rules don't cover, and says which rule to add"; "the review invariant
already requires a target directory 'that the project's ignore rules cover', and `cargo new` writes
`/target` into `.gitignore`"; "The rival: clean outside the library … a new instance of
`issue@git@tools-run-git-past-the-wrapper`."

### Cargo's terms are in scope `##arg-38`

The reply to round 3, the session, dropping a point of the scout's report. Threads:
`thread@permanent-worktree-slots@build-jobs-bound`, `thread@permanent-worktree-slots@target-dir-sentence`.
Key words: "`goal@serves-one-kind-of-project` serves Rust projects only, so `CARGO_TARGET_DIR` and
`CARGO_BUILD_JOBS` are in scope."

### Q1: does the scratch-worktree exception cover a slot? `##arg-39`

The reply to round 5, the session, from the search's verdict on
`design@knowledge-architect@scratch-worktree-outside-git-rules`. Threads:
`thread@permanent-worktree-slots@slot-as-scratch-worktree`, `thread@permanent-worktree-slots@take-resets-slot`.
Key words: "It does so on three grounds: 'it holds a copy of work committed or kept elsewhere,
records nothing durable, and is removed once the test is done'. The scope of that exception is your
ruling. A slot keeps the first two grounds and drops the third"; "(a) … Each take-to-release is one
temporary test … The head is restated as 'removed, or reset by the next `take`, once the test is
done'"; "(b) … `take` would then refuse a slot holding untracked files that are not ignored … The
cost: a slot that a crashed reviewer left dirty stays unusable until someone frees it by hand";
"What (a) costs: a file a reviewer wrote into its worktree by mistake is deleted at the next take.
The invariants already forbid that write."

### Q2: a fourth copy of the writer, a fork on a decision the owner approved `##arg-40`

The reply to round 5, the session, from the search's verdict on
`design@knowledge-architect@a-copy-of-the-writer-per-crate`. Threads:
`thread@permanent-worktree-slots@writer-copy-count`. Key words: "The pool's crate depends only on
`git`, so it needs a fourth copy. That is a fact the head's weighing did not hold, so the weighing
can be reopened, and no goal ranks the two costs"; "Fourth copy (my default): one more site, with
its own test"; "A crate for the writer: one home, at the fixed cost of a published crate:
placeholder, changelog, lockstep version. The work would also move three existing copies."

### The audit run's setup agent runs `take` `##arg-41`

The reply to round 5, the session, from the search's verdict on `design@agent-skills@one-run-pass`.
Threads: `thread@permanent-worktree-slots@dispatch-shape`. Key words: "in an audit workflow, the
run's own setup agent runs `take`, because only the run knows the group count. That keeps the head
as it is."

### The worktree functions refuse `GIT_INDEX_FILE` `##arg-42`

The reply to round 5, the session, from a searcher's point. Threads:
`thread@permanent-worktree-slots@lease-file-owner`. Key words: "The library keeps this variable, per
`design@git@index-file-variable-kept`, and only `init` refuses it. A `take` run under a commit hook
would run `checkout` and `clean` against the wrong index. Decision: the worktree functions refuse
it, as `init` does."

### The rules that count include the clone's `info/exclude` `##arg-43`

The reply to round 5, the session, from a searcher's point. Threads:
`thread@permanent-worktree-slots@clean-under-the-pin`. Key words: "The draft said 'only the
project's own ignore rules count'. That is false as written: the clone's `.git/info/exclude` counts
too, and git cannot pin it. Corrected to 'the project's ignore rules and the clone's
`.git/info/exclude`'. The refusal of a target that isn't ignored is unchanged."

### Q3: `take`'s clean deletes bytes the project wrote, as the principle stands `##arg-44`

After the review of this spec, the session, from the design-conformance axis's finding 3 on
`principle@a-tool-s-writes-lose-nothing-the-project-wrote`. Threads:
`thread@permanent-worktree-slots@slot-as-scratch-worktree`, `thread@permanent-worktree-slots@take-resets-slot`.
No transcript holds it, since it came after the last checkpoint; its points, as the session put
them, not verbatim:

- The checkpoint of the reply to round 6 marked the principle as met by
  `thread@permanent-worktree-slots@slot-as-scratch-worktree`. That is false: the principle exempts
  three kinds of byte, installed paths, the generated list and what the run itself wrote, and
  `take`'s `git clean -fd` deletes untracked files written in a slot under an earlier lease, none of
  the three. Q1 (a) was ruled on that premise.
- (A), the session's recommendation: amend the principle with a fourth kind, "the bytes of a pool
  slot outside the commit it was taken at, written under an earlier lease of the pool". No one
  keeps work in a slot: the invariants send every agent's working files to its scratch directory,
  which `take` never deletes, so a slot's untracked bytes are throwaway work. It is the only shape
  that serves the owner's argument of round 6, `argument@permanent-worktree-slots@arg-24`, that a
  warm slot be reused after throwaway work too. Cost: the principle gains an exception, and a file
  an agent wrote into a slot by mistake is lost at the next `take`.
- (B): keep the principle; `take` skips a slot holding untracked files that no rule ignores, and
  reports it, such slots removed only by `prune` on the owner's word. Cost: every throwaway run that
  leaves a file takes its slot out of reuse, against
  `thread@permanent-worktree-slots@slot-persistence`.
