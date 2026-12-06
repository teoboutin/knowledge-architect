# Feature worktrees: the deliberation

The threads and the arguments of the design discussion this spec was assembled from, its rounds R1 to R10 named in the README's status section. A round is one message of the owner and the session's reply to it. The session's words are quoted; the owner's are attributed.

## Threads

### Feature worktrees live at `<common>/klarch/features/<name>`, under git's common directory `##feature-worktree-home`

Proposed by the session, R1. Final state: approved. Moved by `argument@feature-worktrees@arg-6`,
`argument@feature-worktrees@arg-8`, `argument@feature-worktrees@arg-9`,
`argument@feature-worktrees@arg-10`, reopened by the measurement of `argument@feature-worktrees@arg-42`
that defeated the owner's premise of `argument@feature-worktrees@arg-22`, and settled again by
`argument@feature-worktrees@arg-44` and `argument@feature-worktrees@arg-45`. Shape: the decided
design, "A feature worktree lives at `<common>/klarch/features/<name>`". The owner agreed, R2, and
agreed on the checkpoint, R10.

### Every worktree of the clone reaches the one pool, through git's common directory, with nothing built `##reviewer-pool-shared`

Raised by the owner, R2, `argument@feature-worktrees@arg-24`; answered by the session's measurement,
`argument@feature-worktrees@arg-25`, and its premise narrowed by `argument@feature-worktrees@arg-38`
after the owner asked that the reliance be recorded, `argument@feature-worktrees@arg-32`. Final
state: argued. Shape: the decided design, "Every worktree of the clone reaches the one pool".

### The verb `klarch worktree feature <branch>` makes the feature worktree, with no `--hook` mode `##hook-home`

Proposed by the session, R5, `argument@feature-worktrees@arg-46`; reshaped in R6,
`argument@feature-worktrees@arg-53`; `--hook` dropped on the finding of
`argument@feature-worktrees@arg-74` and the search's verdict, `argument@feature-worktrees@arg-68`.
Final state: approved. The owner took in the verb of the `WorktreeCreate` hook, R6; the session read
that word as covering creation in both modes, `argument@feature-worktrees@arg-53`; the owner agreed
to drop `--hook`, R9, as serving no intended use case, `argument@feature-worktrees@arg-81`, and
agreed on the checkpoint's table, R10, which kept the verb. The reading is put to the owner as D3
of the README. Shape: the decided design,
"`klarch worktree feature <branch>` makes the feature worktree".

### The verb lives in `worktree-pool`, whose purpose is argued again `##feature-in-pool-or-apart`

Proposed by the session, R1, `argument@feature-worktrees@arg-11`; agreed by the owner, R2;
superseded for a time by shape A of `thread@feature-worktrees@feature-verbs-or-text`, then reopened
by `thread@feature-worktrees@hook-home`; the scout's split signal weighed in
`argument@feature-worktrees@arg-64`. Final state: argued. Shape: the decided design, under the verb.

### A session enters its feature worktree with `EnterWorktree` and its `path` argument `##session-enters-feature`

Proposed by the session, R1, as one `cd`, `argument@feature-worktrees@arg-13`; the owner reported it
works under Claude Code, R2, `argument@feature-worktrees@arg-18`; `cd` measured unreliable,
`argument@feature-worktrees@arg-36`; `EnterWorktree` proposed in R3,
`argument@feature-worktrees@arg-37`, and measured by the owner, `argument@feature-worktrees@arg-41`.
Final state: argued. Shape: the decided design, "A session enters its feature worktree with
`EnterWorktree`".

### A session started in the main checkout keeps the main branch's skills and agents, accepted, with a mitigation in this repository's root `CLAUDE.md` only `##old-copies-on-the-branch`

Opened by the session, R7, from the owner's consideration of accepting the cost,
`argument@feature-worktrees@arg-56`; the count, `argument@feature-worktrees@arg-57`, the cost,
`argument@feature-worktrees@arg-58`, the mitigation, `argument@feature-worktrees@arg-59`, and the
fork, `argument@feature-worktrees@arg-60`; the reading of a goal,
`argument@feature-worktrees@arg-69` and `argument@feature-worktrees@arg-80`. Final state: approved.
The owner chose Y, the mitigation, in this repository only, R8, the session's ranking. Absorbs
`thread@feature-worktrees@skills-from-which-checkout` and
`thread@feature-worktrees@session-launched-in-feature`. Shape: the decided design, under
`EnterWorktree`.

### The exit: `ExitWorktree` keep, main moved by fast-forward, the worktree removed, the branch deleted `##feature-exit`

Proposed by the session, R5, `argument@feature-worktrees@arg-48`; reshaped in R6 for a session that
entered with `EnterWorktree`, `argument@feature-worktrees@arg-54`; widened to a local merge by the
search, `argument@feature-worktrees@arg-70`. The owner would not have a session spawned in worktree
mode remove its worktree, R6, `argument@feature-worktrees@arg-50`. Final state: argued. Absorbs
`thread@feature-worktrees@feature-retire-guard`. Shape: the decided design, "The exit, after the
merge".

### Every session that commits works in a feature worktree, in every target project, with no opt-in `##feature-mandatory-or-opt-in`

Proposed by the session, R1, `argument@feature-worktrees@arg-4` and `argument@feature-worktrees@arg-15`.
Final state: approved. The owner chose mandatory, R2, arguing that no opt-in simplifies how the
instructions are written, `argument@feature-worktrees@arg-21`. Shape: the decided design, "Every
session that commits works so".

### The main checkout stays on the main branch, clean, moved by fast-forward alone, a new ask `##main-checkout-state`

Proposed by the session, R1, `argument@feature-worktrees@arg-16`; agreed by the owner, R2; stated as
an ask by the search, `argument@feature-worktrees@arg-72`; its exit widened by
`argument@feature-worktrees@arg-70`. Final state: approved. Shape: the decided design, "The main
checkout stays on the main branch".

### The procedure goes in the primer `##skill-placement`

Opened by the session from the search, R8, as its question Q1, `argument@feature-worktrees@arg-75`, with a new
skill as its default. Final state: approved. The owner placed it in the primer, R9, rejecting both
options, `argument@feature-worktrees@arg-82`; the session supported it with
`argument@feature-worktrees@arg-83` and `argument@feature-worktrees@arg-84`. Shape: the decided
design, "Every session that commits works so".

### A session whose worktree came with a generated name renames its branch `##spawned-branch-name`

Proposed by the session, R5, `argument@feature-worktrees@arg-47`. Final state: approved. The owner
kept the instruction for a later use, R6, `argument@feature-worktrees@arg-49`, while the hook still
placed a spawned session's worktree under `features/`. Once the hook was dropped, R9, the plan review
found the instruction serving no worktree the primer's section covers; D2 of the README puts that to
the owner, its default not to write it.

### One cold build per branch, no warmup `##feature-build-warmup`

Opened by the session, R1, `argument@feature-worktrees@arg-14`. The owner accepted the cold build,
R2, `argument@feature-worktrees@arg-20`; linking and copying a slot's target lost on
`argument@feature-worktrees@arg-30`; reserving a slot lost on the owner's argument, R3,
`argument@feature-worktrees@arg-34`, recorded by `argument@feature-worktrees@arg-40`. Final state:
approved. Shape: losing alternatives.

### The directory name replaces each `/` of the branch name by `+` `##feature-path-from-branch`

Raised by the code-split scout, R8; proposed by the session, `argument@feature-worktrees@arg-77`.
Final state: argued. Shape: the decided design, "A feature worktree lives at
`<common>/klarch/features/<name>`".

### The verb's default commit is HEAD of the worktree it runs in `##feature-default-commit`

Proposed by the session, R8, first as HEAD of the main worktree, `argument@feature-worktrees@arg-61`,
then aligned with `take` on the scout's claim, `argument@feature-worktrees@arg-62` and
`argument@feature-worktrees@arg-76`. Final state: argued. Shape: the decided design, under the verb.

### Point 2 of this repository's git workflow is reworded to a branch checked out in another worktree `##git-workflow-point-2`

Raised by a searcher, R8; proposed by the session, `argument@feature-worktrees@arg-79`. Final state:
argued. Shape: the decided design, "This repository's `CLAUDE.md` follows the procedure".

### Several binaries acting on the pool at once need no mechanism `##pool-version-skew`

Proposed by the session, R2, `argument@feature-worktrees@arg-26`. Final state: argued. Shape: the
decided design, "Several binaries may act on the pool at once".

### The job count across several sessions' takes is an issue outside this work `##jobs-across-sessions`

Raised by the search, R8, `argument@feature-worktrees@arg-67`. Final state: parked. Cause: builds of
several sessions' takes, and their feature worktrees' builds, exceed the job count
`design@worktree-pool@build-jobs-bound` gives one take. Re-entry: the design discussion of the
issue the harvest opens. Shape: the harvest.

### A launch in the worktree for branches that change agent-facing text `##launch-in-worktree-departure`

Proposed by the session, R6, `argument@feature-worktrees@arg-52`. Final state: withdrawn, on the
owner's argument, R7, that a session cannot control how it was launched,
`argument@feature-worktrees@arg-55`.

### A patch-id check before removal `##feature-retire-guard`

Proposed by the session, R1, `argument@feature-worktrees@arg-7` and `argument@feature-worktrees@arg-12`.
The owner argued, R2, that the session's own judgement and one instruction to delete the worktree
would be simpler and more reliable, `argument@feature-worktrees@arg-17`; the session withdrew the check,
`argument@feature-worktrees@arg-27`. Final state: superseded by
`thread@feature-worktrees@feature-exit`.

### Creation by plain git commands in the installed text `##feature-verbs-or-text`

Proposed by the session, R2, `argument@feature-worktrees@arg-28` and `argument@feature-worktrees@arg-29`;
the owner agreed little command was needed, R3, `argument@feature-worktrees@arg-33`;
`argument@feature-worktrees@arg-39` found nothing of endless-engrenage's script to carry over.
Final state: superseded by `thread@feature-worktrees@hook-home`, once the hook and then the
session's own creation needed the location in one place, `argument@feature-worktrees@arg-46` and
`argument@feature-worktrees@arg-53`.

### Which checkout's skills and agents a moved session loads `##skills-from-which-checkout`

Opened by the owner's remark, R2, `argument@feature-worktrees@arg-19`, and the session,
`argument@feature-worktrees@arg-31`; the owner agreed to measure, R3,
`argument@feature-worktrees@arg-35`; measured, `argument@feature-worktrees@arg-36`,
`argument@feature-worktrees@arg-41` and `argument@feature-worktrees@arg-51`. Final state:
superseded by `thread@feature-worktrees@old-copies-on-the-branch`.

### A session launched in its worktree by the harness `##session-launched-in-feature`

Proposed by the session, R5, `argument@feature-worktrees@arg-43`, `argument@feature-worktrees@arg-44`
and `argument@feature-worktrees@arg-45`. The owner said, R6, that the owner would probably not use
the automatic worktrees, would keep spawning sessions in the main checkout and have them move
themselves, `argument@feature-worktrees@arg-49`. Final state: superseded by
`thread@feature-worktrees@old-copies-on-the-branch`.

## Arguments

### No shipped text covers the subject (session, R1) `##arg-1`

Round R1, given by the session. Bears on: (framing; all).

No shipped text covers the subject: "Nothing in the shipped workflow says where a session does its own work." Every worktree instruction concerns dispatched agents (`skill@knowledge-architect-review` lines 124–174, adversarial reviewers, planning auditor, audit workflows), each using `take`/`release`.

### The slot head excludes durable branch work because a slot is detached and reset (session, R1) `##arg-2`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-in-pool-or-apart` (later `thread@feature-worktrees@feature-worktree-home`).

`design@agent-skills@branch-work-takes-no-slot`: "Durable branch work, where commits are made, takes no slot." Its reason "is that a slot is detached, and the next `take` resets it and deletes its new files. A feature worktree has to escape both, so this head gets rewritten or narrowed, not ignored."

### Sharing the permanent slots across parallel sessions already works (session, R1) `##arg-3`

Round R1, given by the session. Bears on: (later `thread@feature-worktrees@reviewer-pool-shared`).

"Sharing the permanent slots across parallel sessions already works." Pool under git's common directory (`design@worktree-pool@pool-location`), leases are exclusive lock files (`design@worktree-pool@slot-lease`), `take --at` defaults to the HEAD of the worktree it runs in (`design@agent-skills@dispatch-shape`): "a session working in a feature worktree can already take reviewer slots, with nothing new built."

### Two sessions in one checkout share one working tree and one HEAD (session, R1) `##arg-4`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-mandatory-or-opt-in`.

"This repository assumes one session." ... "Two sessions in that checkout share one working tree and one HEAD."

### The work takes the full path: the pool's purpose and contract change (session, R1) `##arg-5`

Round R1, given by the session. Bears on: (class).

Full path: "**Function fails.**" `design@knowledge-architect@pool-component` says the crate "keeps a pool of permanent detached worktrees per clone"; feature worktrees are temporary and on a branch. "**Contract fails.** New verbs ... give consumers a new kind of thing to rely on."

### endless-engrenage's in-tree location does not carry over (session, R1) `##arg-6`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`.

endless-engrenage's in-tree location does not carry over: `rejected@worktree-pool@pool-in-a-project-directory-with-a-checker-rule` "already argued against a pool in the project's tree."

### endless-engrenage's --ff-only merge does not carry over (session, R1) `##arg-7`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-retire-guard`.

endless-engrenage's `--ff-only` merge does not carry over: main takes only a GitHub rebase merge, which "gives the commits new SHAs, so "is the branch an ancestor of main?" can never tell whether a branch has landed."

### Under the common directory a feature worktree inherits every property measured of a slot (session, R1) `##arg-8`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`.

For `<common>/klarch/features/<branch>`: "it inherits every property `design@worktree-pool@pool-location` measured. The checker's walk never meets it. The main checkout's `git status` stays empty. Agents keep their Bash, Edit and Read tools there. The main checkout's `CLAUDE.local.md` is loaded there". Cost: "Cargo also reads the main checkout's configuration files".

### The harness's in-tree directory needs an ignore rule per project (session, R1) `##arg-9`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`.

Against rival 1 `.claude/worktrees/<branch>`: "needs an ignore rule, which the rejected entry above covers. It also ties the workflow to one harness."

### A directory outside the checkout draws permission prompts (session, R1) `##arg-10`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`.

Against rival 2, outside the checkout: "the harness may ask for a permission at each action there."

### Slots and feature worktrees share the location and the checks of what a removal may delete (session, R1) `##arg-11`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-in-pool-or-apart`.

Same crate: "both kinds share the location, and they share the checks that decide what a removal may delete: tracked changes, unreached commits, mutation records (`design@worktree-pool@take-resets-slot`). Those decisions change together."

### A patch-id check before removal keeps the pool on git alone (session, R1) `##arg-12`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-retire-guard`.

Patch-id guard (`git cherry origin/main <branch>`) "keeps `principle@a-tool-s-writes-lose-nothing-the-project-wrote` and `design@worktree-pool@pool-depends-on-git-alone`". Against `gh`: "It adds a tool outside git and ties the check to GitHub." Unverified: "A conflict resolved during the rebase changes them".

### One cd enters the worktree, and the main checkout's CLAUDE.md stays loaded (session, R1) `##arg-13`

Round R1, given by the session. Bears on: `thread@feature-worktrees@session-enters-feature`.

One `cd`: "Bash keeps the directory there, because it lies inside the working directory." Consequence: "the harness loads the main checkout's `CLAUDE.md`, from main, not the branch's copy." Rival `EnterWorktree` unmeasured.

### Cargo has no equivalent built in to ccache (session, R1) `##arg-14`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-build-warmup`.

"Cargo has no equivalent built in" to ccache; with seeding, "`design@knowledge-architect@a-build-is-tied-to-its-checkout` still forces the workspace crates to rebuild, so only the dependencies are reused."

### Default mandatory because a second session started in the main checkout otherwise shares the first one's working tree (session, R1) `##arg-15`

Round R1, given by the session. Bears on: `thread@feature-worktrees@feature-mandatory-or-opt-in`.

Default mandatory "because a second session started in the main checkout otherwise shares the first one's working tree." Cost: "for a project that only ever runs one session, a cold build per branch and one more step." Possible fork.

### The main checkout is never edited, and branches start from the remote's main (session, R1) `##arg-16`

Round R1, given by the session. Bears on: `thread@feature-worktrees@main-checkout-state`.

Root never edited, branches from `origin/main`; to check: "`gh pr merge --delete-branch`, run from a feature worktree, tries to check out main locally. That fails while the root holds main."

### The guard can be done more simply and reliably by the session's own judgement plus one instruction to delete the (owner, R2) `##arg-17`

Round R2, given by the owner. Bears on: `thread@feature-worktrees@feature-retire-guard`.

The guard can be done more simply and reliably by the session's own judgement plus one instruction to delete the worktree.

### Entering by cd works only in some harnesses, but only Claude Code is supported, and the owner believes it works there (owner, R2) `##arg-18`

Round R2, given by the owner. Bears on: `thread@feature-worktrees@session-enters-feature`.

Entering by `cd` works only in some harnesses, but only Claude Code is supported, and the owner believes it works there.

### Not seeing an edited CLAUDE.md changes nothing (owner, R2) `##arg-19`

Round R2, given by the owner. Bears on: `thread@feature-worktrees@session-enters-feature`, (opens `thread@feature-worktrees@skills-from-which-checkout`).

Not seeing an edited `CLAUDE.md` changes nothing: the harness reads it once at session start, always so. But skills and subagents are read on use, so the consequence may apply to them; the owner guesses copies in the session's current directory may take precedence.

### One cold build per branch is negligible next to the 10 to 15 cold builds per branch that reviews needed without the (owner, R2) `##arg-20`

Round R2, given by the owner. Bears on: `thread@feature-worktrees@feature-build-warmup`.

One cold build per branch is negligible next to the 10 to 15 cold builds per branch that reviews needed without the pool (how the workflow used to run). Linking the target dir to a permanent slot is welcome if a convenient shape saves the build.

### Adopting projects are mostly the owner's, who wants to work there as in endless-engrenage without an opt-in (owner, R2) `##arg-21`

Round R2, given by the owner. Bears on: `thread@feature-worktrees@feature-mandatory-or-opt-in` (R1's question 3).

Adopting projects are mostly the owner's, who wants to work there as in endless-engrenage without an opt-in; no opt-in simplifies how the instructions are written.

### Usually 2 or 3 sessions, up to 5 (owner, R2) `##arg-22`

Round R2, given by the owner. Bears on: (R1's question 1), `thread@feature-worktrees@feature-worktree-home`.

Usually 2 or 3 sessions, up to 5; multiple checkouts are inconvenient; the owner wants `claude rc` to spawn several sessions from one checkout; the harness's automatic worktrees are no option because (owner's premise, later defeated in R5) they lose the shared review slots.

### One worktree rarely serves several sessions; one session finishes the branch (owner, R2) `##arg-23`

Round R2, given by the owner. Bears on: (R1's question 2).

One worktree across several sessions: yes, but it almost never happens; one session finishes the branch; the rare case rests on the owner's caution.

### A take run in a feature worktree must lease from the main checkout's pool (owner, R2) `##arg-24`

Round R2, given by the owner. Bears on: (opens `thread@feature-worktrees@reviewer-pool-shared`).

Key point unaddressed: in the feature worktree the session runs the klarch binary of that worktree, and `take` would lease a local slot, defeating the reviewer slots; it must take from the root checkout.

### The pool finds its directory with common_dir (crates/worktree-pool/src/pool.rs:84), which runs git rev-parse (session, R2) `##arg-25`

Round R2, given by the session. Bears on: `thread@feature-worktrees@reviewer-pool-shared`.

"The pool finds its directory with `common_dir` (`path@worktree-pool@src/pool.rs` line 84), which runs `git rev-parse --git-common-dir` (`path@git@src/worktree.rs` line 82-84). Every linked worktree of a clone has the same common directory ... Every binary resolves `<main>/.git/klarch/`. Your layout gets this from git, with no code of ours." Measured.

### two binaries of different versions can now act on one pool at the same time (session, R2) `##arg-26`

Round R2, given by the session. Bears on: `thread@feature-worktrees@pool-version-skew`.

"two binaries of different versions can now act on one pool at the same time." Default no new mechanism: "The pool already skips a slot whose state or take record it cannot read (`design@worktree-pool@take-resets-slot`)." "Only the concurrency is new."

### git's refusal and the merge predicate make a patch-id check redundant (session, R2) `##arg-27`

Round R2, given by the session. Bears on: `thread@feature-worktrees@feature-retire-guard`.

Owner's simpler shape holds: "git already refuses to remove a dirty worktree"; "Commits not on main are already excluded. The merge predicate of `instructions@git-workflow` point 5 checks that the pull request's head equals `HEAD`". "My patch-id check would add nothing to this, so I withdraw it." Session must leave the worktree first.

### Creation is two git commands too, so text alone may do (session, R2) `##arg-28`

Round R2, given by the session. Bears on: `thread@feature-worktrees@feature-verbs-or-text`.

Creation is plain git too (`git worktree add -b ... origin/main`). Shape A text only: `thread@feature-worktrees@feature-in-pool-or-apart` superseded; `list` and `prune` read `worktrees/` alone (`path@worktree-pool@src/pool.rs` line 97). Shape B verb: "a session cannot get the path wrong"; trap "`--git-common-dir` without `--path-format=absolute` prints the relative path `.git`". Recommends A: "the task is two git commands, and git's own refusals guard both"; "B adds a new kind of thing to the pool's contract and a rewrite of its purpose head, for a saving of one command per branch."

### Taking the task into the tool is the owner's decision (session, R2) `##arg-29`

Round R2, given by the session. Bears on: `thread@feature-worktrees@feature-verbs-or-text`.

Owner's decision: `goal@tasks-a-tool-does-better-are-the-tool-s` makes a task the tool's "once knowledge-architect's owner has taken the task in". Full path either way: new mandatory procedure for every adopting project, rewrite of `design@agent-skills@branch-work-takes-no-slot`.

### Linking a slot's target loses on the checkout tie and the shared lock; copying writes it whole (session, R2) `##arg-30`

Round R2, given by the session. Bears on: `thread@feature-worktrees@feature-build-warmup`.

Linking loses: "The build is tied to its checkout" (rebuild at each switch); "The slot's target is in use ... the feature session and the reviewer would wait on each other's build lock and overwrite each other's output." Copying: ext4, no reflink, "5.4 to 6.4 GB for the two largest slots here". Closes `argued`, no warmup.

### A session that starts at the root and then cds into a feature worktree may load the root's copies, which are main's (session, R2) `##arg-31`

Round R2, given by the session. Bears on: `thread@feature-worktrees@skills-from-which-checkout`.

"A session that starts at the root and then `cd`s into a feature worktree may load the root's copies, which are main's. This repository edits installed skills on branches and re-installs them there." To measure; "This checks only the harness's mechanics, which `instructions@verify-before-relying` admits."

### Must record that the procedure now relies on the pool being inside .git (owner, R3) `##arg-32`

Round R3, given by the owner. Bears on: `thread@feature-worktrees@reviewer-pool-shared`.

Must record that the procedure now relies on the pool being inside `.git`; a change of location could break it.

### Little command seems needed; endless-engrenage's script may have done more (owner, R3) `##arg-33`

Round R3, given by the owner. Bears on: `thread@feature-worktrees@feature-verbs-or-text`.

Agrees little command is needed; asks whether endless-engrenage's version did more, perhaps only C++ toolchain specifics.

### A feature worktree could reserve a permanent slot for its whole life, but that is too much machinery and would cost the (owner, R3) `##arg-34`

Round R3, given by the owner. Bears on: `thread@feature-worktrees@feature-build-warmup`.

A feature worktree could reserve a permanent slot for its whole life, but that is too much machinery and would cost the "installed text only" scope limit.

### Skills rarely change in a target project but do on most branches here (owner, R3) `##arg-35`

Round R3, given by the owner. Bears on: `thread@feature-worktrees@skills-from-which-checkout`.

No issue remembered in endless-engrenage; in a target project skills rarely change; but here the main work is rewriting skills and agents, so it could be bothersome.

### Measured: after a cd, the root's skills and agents still load, and cd does not persist reliably (session, R3) `##arg-36`

Round R3, given by the session. Bears on: `thread@feature-worktrees@skills-from-which-checkout`, `thread@feature-worktrees@session-enters-feature`.

Measured: "**A `cd` does not change which skills and agents the session uses.**" "**Your guess that copies in the working directory take precedence does not hold**, at least not after a `cd`." "**For this repository it is a real problem.**" "**`cd` also did not persist reliably.** ... so "one `cd`" is not a reliable way to enter the worktree in any case."

### EnterWorktree with path is the remaining candidate (session, R3) `##arg-37`

Round R3, given by the session. Bears on: `thread@feature-worktrees@session-enters-feature`.

Candidate `EnterWorktree` with `path`: documented to switch "into a worktree that already exists"; `ExitWorktree` "will not remove a worktree entered this way"; prompt says it "loads project configuration (CLAUDE.md, settings) from that location". If `-ROOT`: "a session started at the root cannot use its branch's skills"; fallback to start in the worktree "conflicts with spawning every session from one checkout with `claude rc`".

### The procedure relies on the pool being found from git's common directory (session, R3) `##arg-38`

Round R3, given by the session. Bears on: `thread@feature-worktrees@reviewer-pool-shared`.

Narrower premise: "**The procedure relies on the pool being found from git's common directory.**" Breaks: "a pool placed relative to the worktree's top level, for example the rejected `.klarch/worktrees/`". Does not break: "a pool outside `.git` whose path is derived from the common directory." Recording: new agent-skills head lists `design@worktree-pool@pool-location` under **Relies on**; `design@worktree-pool@pool-location` gains one premise sentence.

### Nothing of endless-engrenage's script carries over (session, R3) `##arg-39`

Round R3, given by the session. Bears on: `thread@feature-worktrees@feature-verbs-or-text`.

endless-engrenage's `wt` did more, none applies: "`new` also configured and built the CMake preset. Here, cargo builds on demand." "`gates` chose gates by what the diff can reach ... Here that is `cargo x gates` plus the blocking CI run." "`retire` merged into main with `--ff-only` ... Here, main takes only GitHub's rebase merge." So shape A stands; `thread@feature-worktrees@feature-in-pool-or-apart` superseded.

### Reserving a slot loses on machinery and scope (session, R3) `##arg-40`

Round R3, given by the session. Bears on: `thread@feature-worktrees@feature-build-warmup`.

Closed on owner's argument: "Reserving a slot ... would add machinery to the pool and lose the scope limit of installed text only."

### Measured by the owner: after EnterWorktree, the root's skill and agent load (owner, R4) `##arg-41`

Round R4, given by the owner. Bears on: `thread@feature-worktrees@session-enters-feature`, `thread@feature-worktrees@skills-from-which-checkout`.

Fact from the owner's interactive run: after `EnterWorktree` into `feat-x`, `probe-skill` gave SKILL-ROOT, `branch-only-skill` was not listed, `probe-agent` replied AGENT-ROOT. Also suggests testing with a subagent entering a worktree under the current project.

### Measured: a worktree in the harness's default directory leases from the same pool (session, R5) `##arg-42`

Round R5, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`.

Owner's premise gives way to measurement: "A worktree at `path@elsewhere@scratch-repository/.claude/worktrees/harness-x` took slot 3 from the main checkout's pool, like the feature worktree did. That reopens the location of feature worktrees."

### Claude Code's documentation on worktrees, hooks, spawn mode and skill discovery (session (subagent report), R5) `##arg-43`

Round R5, given by the session (subagent report). Bears on: `thread@feature-worktrees@feature-worktree-home`, `thread@feature-worktrees@session-launched-in-feature`, `thread@feature-worktrees@skills-from-which-checkout`.

Documentation facts: default worktree "under `.claude/worktrees/<name>/` ... on a new branch named `worktree-<name>`"; "Configuring a WorktreeCreate hook replaces that default git behavior"; hook prints "the path as the last non-empty line of stdout"; refuses paths with `.`/`..` or through a symlink; a directory under `.git/` "not documented; test it"; `--spawn worktree`: "each on-demand session gets its own git worktree"; skills load "from `path@elsewhere@scratch-repository/.claude/skills/` in the directory where you start it"; "Project subagents are discovered by walking up from the current working directory"; no setting controls location.

### Measured: a WorktreeCreate hook places the worktree under .git, and the launched session loads its skills (session, R5) `##arg-44`

Round R5, given by the session. Bears on: `thread@feature-worktrees@feature-worktree-home`, `thread@feature-worktrees@session-launched-in-feature`, `thread@feature-worktrees@skills-from-which-checkout`.

Measured: "**Location.** The harness accepts a worktree under `.git/`." "**Skills and agents.** The session is launched in the worktree, so it loads the branch's skills and agents." Branch takes the hook's name (else `worktree-<name>`). Remote Control documented, not measured. Review slots still shared; `klarch transcript` still finds sessions (`design@transcript@transcript-directory-resolution`); `CLAUDE.local.md` still from main checkout.

### Of the four shapes, only the harness worktree with our hook stands (session, R5) `##arg-45`

Round R5, given by the session. Bears on: `thread@feature-worktrees@session-launched-in-feature`, `thread@feature-worktrees@feature-worktree-home`.

Shapes: "**E** is out on the measurement: this repository's branches rewrite skills and agents." "**M** is out on the fact you reported: you spawn sessions from one checkout with `claude rc`." "**D** loses to H for three reasons: the ignore rule every adopting project would need, the `worktree-` prefix on every branch, and the location being the harness's to decide." "**H** stands. It reopens `thread@feature-worktrees@feature-verbs-or-text`".

### A verb of the tool keeps the pool's location in one place (session, R5) `##arg-46`

Round R5, given by the session. Bears on: `thread@feature-worktrees@hook-home`, `thread@feature-worktrees@feature-verbs-or-text`, `thread@feature-worktrees@feature-in-pool-or-apart`.

Recommends (a) a `klarch` verb: "Under (b) or (c), each project's settings or script holds a second copy of that path. A later change of the location would break those copies with no error from any check." "Under (a), the location stays in the pool's code". (b) "does not run on Windows"; (c) new kinds of installed file. Cost: "this ends the "installed text only" scope."

### Spawn mode gives a generated name, such as bold-oak-a3f2  (session, R5) `##arg-47`

Round R5, given by the session. Bears on: `thread@feature-worktrees@spawned-branch-name`.

Spawn mode gives "a generated name, such as `bold-oak-a3f2` ... before the session knows its task." Default: rename with `git branch -m`; cost "a worktree's directory name and its branch name differ"; rival `claude -w <branch>` "not spawned by `claude rc`".

### The session lives in its worktree, so removal is git -C <root>  (session, R5) `##arg-48`

Round R5, given by the session. Bears on: `thread@feature-worktrees@feature-exit`.

The session lives in its worktree, so removal is `git -C <root> ...` as its last step; unmeasured: shell survival, a `WorktreeRemove` hook, `cleanupPeriodDays`.

### The owner would probably not use Remote Control's automatic worktrees (owner, R6) `##arg-49`

Round R6, given by the owner. Bears on: `thread@feature-worktrees@spawned-branch-name`, `thread@feature-worktrees@session-launched-in-feature`.

The owner would probably not use Remote Control's automatic worktrees; sessions would keep being spawned at the root checkout and move to a worktree themselves by instruction. The rename instruction is still worth keeping since the owner or another project might use spawn mode later.

### The owner would not have a session spawned in worktree mode remove it, and will avoid the automatic worktrees (owner, R6) `##arg-50`

Round R6, given by the owner. Bears on: `thread@feature-worktrees@feature-exit`.

The owner would not have a session spawned in worktree mode remove it, and will avoid the automatic worktrees.

### Measured: a session that moves itself keeps main's skills for its whole life (session, R6) `##arg-51`

Round R6, given by the session. Bears on: `thread@feature-worktrees@skills-from-which-checkout`, `thread@feature-worktrees@session-launched-in-feature`.

Measured: "a session that moves itself keeps main's skills for its whole life". Consequences: "**run main's copy of every installed skill**"; "**not see a skill the branch adds**"; "**dispatch main's definition of every agent**, so a review before the merge of a branch that rewrites a reviewer runs the old reviewer." "That is a step back from today." For adopting projects "the cost is small".

### Default departure in this repository's CLAUDE.md for branches changing agent-facing text (launch in the worktree) (session, R6) `##arg-52`

Round R6, given by the session. Bears on: `thread@feature-worktrees@session-launched-in-feature`.

Default departure in this repository's `CLAUDE.md` for branches changing agent-facing text (launch in the worktree). "I see no third shape: the harness offers no way to reload skills mid-session that I could find."

### The single-location argument holds when sessions make their own worktree (session, R6) `##arg-53`

Round R6, given by the session. Bears on: `thread@feature-worktrees@hook-home`.

Argument for (a) holds in the move-yourself mode too: installed text "would otherwise carry `$(git rev-parse --git-common-dir)/klarch/features/<branch>`, a second copy of the pool's location in every project". Proposal: `klarch worktree feature <branch>`, from `origin/main`, refuses existing branch or path, prints the path, `--hook` mode. Reads "take this task in" as covering both modes.

### Leaving with ExitWorktree keep before the removal (session, R6) `##arg-54`

Round R6, given by the session. Bears on: `thread@feature-worktrees@feature-exit`.

`ExitWorktree` `keep` first, then remove: "It drops the unmeasured shell-survival question, because the session leaves before the removal."

### A session cannot control how it was launched (owner, R7) `##arg-55`

Round R7, given by the owner. Bears on: `thread@feature-worktrees@launch-in-worktree-departure`.

The departure is useless: a session cannot control how it was launched.

### Considers accepting that sessions apply older versions of skills and agents they edit, because every other shape that (owner, R7) `##arg-56`

Round R7, given by the owner. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

Considers accepting that sessions apply older versions of skills and agents they edit, because every other shape that solves it carries too many specific conditions of use.

### Measured: 63 of 300 commits on main change shipped text (session, R7) `##arg-57`

Round R7, given by the session. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

Measured: 63 of 300 commits change shipped text, 25 a shipped agent. "Per branch the share is higher ... So the cost hits a large share of this repository's branches, but rarely an adopting project's."

### The exact cost of old copies, and what stays the branch's (session, R7) `##arg-58`

Round R7, given by the session. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

Exact cost: follows main's copy, cannot load an added skill, dispatches main's agent ("a branch that rewrites a reviewer is judged by the old reviewer. The reviewer's brief still comes from the branch's session"). "What does not change: the files it edits, the gates and the checker are all the branch's."

### A mitigation the session triggers from its own diff (session, R7) `##arg-59`

Round R7, given by the session. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

Mitigation: "Nothing here depends on how the session was launched. The trigger is a condition the session reads from its own diff, `git diff --name-only origin/main -- .claude/`." Rule 1: changed/added skill read whole with Read. Rule 2: changed agent dispatched as general-purpose with the worktree's agent file in the brief; "Its tool list then widens to all tools." Home: this repository's `CLAUDE.md`; point 2 departs from `skill@knowledge-architect-review`, to be argued there.

### The fork X or Y, and the session's ranking Y (session, R7) `##arg-60`

Round R7, given by the session. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

Fork X/Y; failure mode X "silent: no check reports that the old copy ran", Y "a forgotten rule is also silent, in fewer cases". Session's ranking Y: "The reviewer case is where the cost lands on a merge: a branch whose purpose is to change a review axis gets that axis judged by the version it replaces." Reopening fact: "a review that passed a branch which the branch's own new reviewer, run afterwards, would have failed."

### The draft starts at the main checkout's HEAD after a pull (session, R8) `##arg-61`

Round R8, given by the session. Bears on: `thread@feature-worktrees@feature-default-commit`.

Undiscussed draft choice: start at the main checkout's HEAD after `git pull --ff-only` rather than `origin/main`: "That way the verb needs no particular remote name."

### The scout's claims on take's default and the ref-write rules hold (session (scout, verified), R8) `##arg-62`

Round R8, given by the session (scout, verified). Bears on: `thread@feature-worktrees@feature-default-commit`, `thread@feature-worktrees@feature-in-pool-or-apart`, `thread@feature-worktrees@feature-path-from-branch`.

Scout claims checked: "`take` defaults to "HEAD of the worktree the command runs in" (`path@cli@src/cli/worktree.rs` line 46), and my draft gave `feature` the main worktree's HEAD." "The `git` crate says its worktree operations are "no part of" the write side's rules on refs (`path@git@src/lib.rs` line 13-14)." Threads to open: verb in `worktree-pool` or own crate, where the hook reader goes, branch names with `/`, ref-write rules.

### The pool's location head is widened, not reversed (session (search), R8) `##arg-63`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@reviewer-pool-shared`, `thread@feature-worktrees@feature-worktree-home`.

`design@worktree-pool@pool-location` conflicts: "**A widening, no reversal.**" Gains `features/` and the premise; its costs (Cargo configuration, permission prompts) "apply to feature worktrees too".

### The pool's purpose is argued again against the scout's split signal (session (search), R8) `##arg-64`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@feature-in-pool-or-apart`.

`design@knowledge-architect@pool-component`: "**The purpose is argued again**" as "the worktrees a clone keeps under its common directory for its sessions and its agents", against the scout's split signal: "a crate of its own for feature worktrees would either copy the pool's location or depend on the pool for it, which is the very second copy you asked to avoid."

### The verb list gains feature; the name ranking is not reopened (session (search), R8) `##arg-65`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@hook-home`.

`design@knowledge-architect@worktree-pool-and-klarch-worktree-names`: "**The verb list gains `feature`. The name ranking is not reopened.** That ranking was yours, between two names, and no argument here ranks those names differently."

### The rule that branch work takes no slot stands (session (search), R8) `##arg-66`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@feature-worktree-home`.

`design@agent-skills@branch-work-takes-no-slot`: "**The rule stands.** The new head that argues where durable branch work goes is the one that widens."

### The job count across takes is an issue outside this work (session (search), R8) `##arg-67`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@jobs-across-sessions`.

`design@worktree-pool@build-jobs-bound`: "The job count divides the machine among the agents of one take. With 2 to 5 sessions, several takes run at once, plus each feature worktree's cold build. This already happened when you used several checkouts. A shared pool now makes a fix possible: count every live lease, not one take's." Outside this work; an issue opens.

### The one-time setup issue is settled by dropping the hook (session (search), R8) `##arg-68`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@hook-home`.

`issue@agent-skills@a-one-time-technical-setup-has-no-place-a-project-gets-it-from`, trigger met: settled by dropping `--hook`.

### Reading A of the goal: main's copy is the recorded design until the merge (session, R8) `##arg-69`

Round R8, given by the session. Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

`goal@agents-work-without-drift`, reading A: the goal's words "the design the project has recorded", changing "only by a change that reverses it on purpose". "A branch is such a change, and until it merges, main's copy of a skill is the recorded design. So a session that follows main's copy while rewriting it does not drift. Reading B ... would put a remedy in every adopting project's installed text."

### The exit covers a local merge (session (search), R8) `##arg-70`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@feature-exit`, `thread@feature-worktrees@main-checkout-state`.

`design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`: "**The exit covers a local merge.** The record says thaum and rootpoint merge locally." `git pull --ff-only` where the merge was remote; `git -C <main checkout> merge --ff-only <branch>` where local, before removal.

### Measured: the transcript's branch follows EnterWorktree (session (search), R8) `##arg-71`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@session-enters-feature`.

`issue@transcript@list-branch-misses-a-session-that-worked-in-a-worktree`: "**Not worsened. I measured it.**" 47 lines `gitBranch` `main`, 21 `feat-x`; "`list --branch` finds a session that entered its worktree."

### The main checkout kept on main is a new ask (session (search), R8) `##arg-72`

Round R8, given by the session (search). Bears on: `thread@feature-worktrees@main-checkout-state`.

`principle@ask-by-reliance`: keeping the main checkout on main is a new ask; the setup skill's list of asks gains it, per `design@agent-skills@asks-stated-in-installed-text`.

### The gap is provable from the text (session (search), R8) `##arg-73`

Round R8, given by the session (search). Bears on: (all).

`design@agent-skills@behaviour-additions-need-real-use`: "the gap is provable from the text, since no installed text says where branch work is done. The harness measurements are mechanics."

### The hook serves only a spawn mode no project uses (session, R8) `##arg-74`

Round R8, given by the session. Bears on: `thread@feature-worktrees@hook-home`.

Finding: "You took the task in when the hook was how sessions would get their worktree. You have since said sessions will create and enter their own worktree ... `--hook` now serves only a spawn mode no project uses." Default drop; "This also removes the scout's second signal, a harness format in the pool."

### Which skill holds the procedure: a new branch-work skill or the existing ones (session, R8) `##arg-75`

Round R8, given by the session. Bears on: `thread@feature-worktrees@skill-placement`.

Q1: activity "working on a branch under a linear history" (`goal@agents-get-a-complete-workflow`) has no skill (`issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing`). (a) new `knowledge-architect-branch-work` skill, "keeps to `design@agent-skills@one-skill-per-activity`"; (b) steps in development and review skills: "two skills then each hold steps of an activity that is neither's", would have to argue the departure. Default (a).

### feature defaults to the HEAD of the worktree it runs in, like take (crates/cli/src/cli/worktree.rs:46) (session, R8) `##arg-76`

Round R8, given by the session. Bears on: `thread@feature-worktrees@feature-default-commit`.

"`feature` defaults to the HEAD of the worktree it runs in, like `take` (`path@cli@src/cli/worktree.rs` line 46). Run from the main checkout after `git pull --ff-only`, that is main's tip."

### In the directory name, / becomes +, as the harness does (session, R8) `##arg-77`

Round R8, given by the session. Bears on: `thread@feature-worktrees@feature-path-from-branch`.

"In the directory name, `/` becomes `+`, as the harness does. This gives one directory per branch. Otherwise `git worktree remove` leaves the empty parent directory behind. The verb refuses an existing path, so a clash between `a/b` and `a+b` is refused, not merged."

### git worktree add -b refuses an existing branch itself (session, R8) `##arg-78`

Round R8, given by the session. Bears on: (ref writes; `thread@feature-worktrees@hook-home`).

"`git worktree add -b` refuses an existing branch itself. The `git` crate states that its worktree operations are outside the write side's rules (`path@git@src/lib.rs` line 13-14). So `design@git@ref-writes-never-overwrite-another-writer` does not apply."

### CLAUDE.md point 2 a branch that a live worktree has checked out is rewritten only after that worktree is removed (session, R8) `##arg-79`

Round R8, given by the session. Bears on: `thread@feature-worktrees@git-workflow-point-2`.

`CLAUDE.md` point 2 "a branch that a live worktree has checked out is rewritten only after that worktree is removed": "Read literally, it would forbid every amend and fixup inside a feature worktree." Reworded to cover only a branch checked out in another worktree.

### A branch that moves the pin in an adopting project runs the old installed copies (session (searcher, met outside), R8) `##arg-80`

Round R8, given by the session (searcher, met outside). Bears on: `thread@feature-worktrees@old-copies-on-the-branch`.

"A branch that moves the pin in an adopting project runs the old installed copies": covered by reading A.

### The hook serves no intended use case (owner, R9) `##arg-81`

Round R9, given by the owner. Bears on: `thread@feature-worktrees@hook-home`.

The hook serves no intended use case.

### The primer is the installed equivalent of each project's branch instructions (owner, R9) `##arg-82`

Round R9, given by the owner. Bears on: `thread@feature-worktrees@skill-placement`.

The primer: projects today define their branch and git workflow instructions in their root `CLAUDE.md`; the installed equivalent of that is the primer; every session touching the project needs it.

### The head that bounds the primer supports the primer (session, R9) `##arg-83`

Round R9, given by the session. Bears on: `thread@feature-worktrees@skill-placement`.

Supports the owner: `design@agent-skills@primer-limit` says the primer holds "what every session needs and no installed skill delivers", and "a statement that the setup skill would have every root `CLAUDE.md` write alike belongs in the primer". "The worktree procedure is exactly such a statement".

### A skill would need a primer line anyway, since the procedure applies before the first edit (session, R9) `##arg-84`

Round R9, given by the session. Bears on: `thread@feature-worktrees@skill-placement`.

Timing: "The procedure has to apply before a session's first edit. A skill only loads at a moment the primer names, so a skill would still need a primer line pointing to it, plus the session following that pointer." Primer placement "leaves `design@agent-skills@one-skill-per-activity` untouched"; the branch-work issue stays open.

### The work is one branch, so its plan document is a spec (session, R9) `##arg-85`

Round R9, given by the session. Bears on: (plan).

"The work is one branch, so its plan document is a spec, `feature-worktrees`."

### The premortem's seven causes and their outcomes (session, R9) `##arg-86`

Round R9, given by the session. Bears on: premortem, all decided threads.

Seven causes (the Premortem section of the README): (1) edit in main checkout before worktree, not silent, slip, no tripwire; (2) `EnterWorktree` changes, not silent; (3) abandoned worktrees pile up, fails condition 2 of the tripwire standard, dropped; (4) main checkout not on main, caught by the rebase check, claim: verb prints the commit used; (5) same branch name twice, claim with test; (6) pool moved out of common dir, **Relies on**, claim with test that `take` in a feature worktree leases under `<common>/klarch/worktrees/`; (7) Skill tool copy followed, slip. "Every cause stresses a decided thread, and none defeats one. No acceptance criterion comes out of it".
