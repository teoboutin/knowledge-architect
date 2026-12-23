# What the tools and the workflow hold to together

## A printed project-relative path is spelled where it is printed, not where it is joined `subject:a-printed-path-is-spelled-where-it-is-printed`

A project-relative path that `model`, `check`, `query`, `create` or `xtask` prints, or writes in a
repair it suggests, is spelled as `design@knowledge-architect@printed-paths-with-slashes` has it through `model`'s
function `slashed`. `git` spells the paths it prints by a function of its own, per
`design@git@paths-to-git-with-slashes`. Other crates print a path too. Those of `transcript` are no
project's: they are absolute, or relative to the transcript directory, as `Corpus::name` of
`path@transcript@src/reader/corpus.rs` gives them, and under `show --redact` their private part is written
as a placeholder, per `design@transcript@home-paths-from-tilde`. The pool prints absolute worktree
and scratch paths as the system writes them. New allocations use the principal
checkout. Existing worktrees under the common Git directory remain discoverable
under `design@worktree-pool@pool-location`. The paths of the
repository that `history` reports are relative to the top level of the repository whose history it
reads, and printed as git names them, from git's own output, which spells them with `/` on every
system, so `history` needs no spelling function, and `git` publishes none: a public function of
`git` that spells a path for what is printed loses to
`design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`. The path of a message file `reword` cannot
read, printed as the caller gave it, and the working directory `cli` names in an error of
`klarch history`, printed as the system writes it, are no paths of the repository. `gates` prints a
gate's log path, written `target/gates/<gate>.log` with `/` in its own text, and the clean gate's
paths as git prints them, with `/` on every system, as `history` does; the log directory it names
when it cannot create it is the project's root as the system writes it, joined with `target/gates`
spelled with `/`, which Windows also reads as a separator. What `mutate` prints on Windows is outstanding, in
`issue@mutate@the-hand-mutation-fails-in-several-ways-on-windows`.

The nearest rival builds every `PathBuf` with `/`: its sites are each `join` and each `push`, more than
the sites that print, and each is one to forget. A change of `Finding` alone lost: other sites print a
path, and a finding's text can hold `\` as a character of its own.

- `relies-on` `design@knowledge-architect@printed-paths-with-slashes`
- `relies-on` `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

## An ask the checker does not check is read at adoption and at each pin move, by no standing audit `subject:ask-read-at-adoption-and-at-its-pin-move`

Verify the prerequisites that `design@knowledge-architect@ask-checked-where-cheaper` leaves to
reading at adoption and again at each pin move. Setup reads the configuration
and consumer record. Crossed Migration entries identify changed requirements
under `design@knowledge-architect@changelog-the-pin-reads`. An unchanged
requirement can also lapse while a project stays on one version.

The two occasions over a standing audit axis that verifies every ask again: the session ranked the
reading such an axis costs in every audit above the cost of an ask that lapses after adoption
unseen, which no goal ranks.

- `relies-on` `design@knowledge-architect@ask-checked-where-cheaper`
- `relies-on` `design@knowledge-architect@changelog-the-pin-reads`

## Why do operating conditions differ between tools? `subject:no-root-operating-condition`

State a tool's conditions where the tool relies on them. If review finds an
exclusion that ordinary use actually encounters, revisit both the implementation
and the disputed boundary. Ask the owner where the intended use is unclear.
Referring every hypothetical exclusion for approval would spend the owner's
time on cases the record and evidence already settle, repeat that investigation, and still miss
exclusions nobody thought to question.

Consider a blanket assumption that no other process changes refs,
the index or the files a command uses. The worktree pool deliberately
supports several agents sharing a clone. Its lease protects one slot.
See `design@worktree-pool@slot-lease`. A mutation run has to account
for edits made to the file while the run is in progress. Even a
command left running after an interruption can change a file claimed
by a later run. See `design@mutate@hard-kill-leaves-the-command`
and `design@mutate@restore-by-comparison`.

A blanket assumption could dismiss precisely the interference a tool
exists to handle. Listing every exception at the root would still
require reasoning about each operation, far from the design that
explains which interference matters.

## State the operating conditions of each tool where it relies on them `subject:shipped-tool-operating-condition-is-an-ask`

When absence of a condition can make a tool give an unreliable result,
state that dependency in the tool's design and make it discoverable at
setup or before use. A history rewrite requires ancestry checks even
when ordinary development is linear. A statement about typical projects
cannot establish that a particular range is safe.

- `relies-on` `design@knowledge-architect@ask-by-reliance`

## How can tools agree across different projects? `subject:agreement-across-tools`

Our checkout exercises one combination of conventions. A command
that assumes every project uses our Cargo alias could agree with
the handbook here even if it never consulted the manifest. Two tools
that both read the manifest can still interpret the same declaration
differently. Varying the project exposes the first problem. Following
a fact through several operations can expose the second.

### Derive project-specific answers from declared inputs `principle:declared-project-inputs`

Identify which facts vary between adopting projects. Trace each
to a declaration, an observation of the project or a documented
default. Try an adopter whose layout or command differs from ours.
Does the answer follow that project's inputs?

For generated material, identify the inputs needed to reproduce it.
A contributor using a different checkout should be able to tell why
their result differs. Check for incidental dependencies on the working
directory, local configuration or files outside the selected revision.

### Give each answer one authoritative computation `principle:one-computation-per-answer`

When two operations appear to answer the same question, compare
their inputs, scope and the meaning of the answer. Where these agree,
share the logic that determines it. Independent implementations can
drift each time one gains support for another case.

An independent check needs a different basis for its answer. An
oracle that repeats the production computation can reproduce the
same error and leave it undetected.

Where the questions differ, identify the facts both callers need.
A checker and an exploration tool should agree on which declarations
they found in the same tree. A missing identity can warrant a finding
while the exploration tool still shows the passage for repair.

Try changing one input that both use. Would each caller see the
change? Follow the result through selection and presentation. A
correctly resolved citation can still disappear from a reverse lookup.

### Where can the answers legitimately differ?

A contributor checking whether generated instructions are current
and one deciding whether to repair them need the same comparison.
Writing the exact bytes into Git's index poses a different question.
See `design@check@generated-text-compared-without-line-endings`.

Several interfaces can offer the same comparison. Whether another
interface would help depends on where contributors need it and what
they can already do there. The cost of maintaining two interpretations
arises even behind a single interface if different paths compute
the answer independently.

## The base of a project's branches is one manifest key, `[project] base`, which every tool that needs it reads `subject:the-branch-base-is-one-project-key`

The revision a project's branches are cut from and merge into is one key of the manifest,
`[project] base`, which `model` parses and refuses where it is empty, opens with `-` or holds
whitespace, and which every tool that needs the base reads: the history commands, per
`design@history@range-and-base`, and `commits`, for the branch whose SHAs it refuses, per
`design@check@branch-shas-are-refused`. One key states one fact of the project; a key in the table
of each tool that reads it would leave a project to keep them equal by hand.

## The base key names a whole revision, and a project names its remote alike in every clone `subject:the-base-key-names-a-whole-revision`

The value of `[project] base`, per `design@knowledge-architect@the-branch-base-is-one-project-key`,
is a whole revision, such as `origin/main`, and a project names the remote alike in every clone.
A remote-tracking ref lies in git's common directory, so it resolves alike in every worktree of a
clone, a feature worktree's included. The owner reported that `origin`, the name `git clone` gives the remote, is the name most people
work with, as far as the owner knows, and judged that naming it alike in every clone is a small
requirement for an adopting project. The rival, a key naming the branch alone with its remote read
from the checkout's configuration, finds none where the base is needed: a branch has no upstream
before its first push, since `cargo klarch worktree feature` starts it from a commit; a checkout of
one commit, as `path@knowledge-architect@.github/workflows/ci.yml` makes, leaves HEAD on no
branch; and in a fork the branch's remote is the fork, not the repository it merges into. The
local main branch's remote, read instead, needs a local main branch that a checkout of one commit
need not hold. The cost: in a clone whose merge target is another remote's, as a fork's clone whose
`origin` is the fork, the key names a base that lags the merge target, which shows as findings
whose repair names a fetch, or names nothing, which refuses the run; such a clone passes `--base`
to the command.

- `relies-on` `design@knowledge-architect@the-branch-base-is-one-project-key`

## No check and no gate reads the history before the base of the branch it judges `subject:no-history-beyond-the-branch`

This limit applies to routine verification. It leaves deliberate historical investigation available.

Every built-in check and verification gate judges the tree it is given and,
where it judges commits, the commits of the branch alone: `commits` judges the range it is given,
from the branch's base in the gates, or HEAD alone, per
`design@check@check-reads-no-range-of-history`, and no check
compares a file with its content at a tag, a release or any commit before that base. A question to
git about the base itself is within the rule: the gate `rebased` of `path@gates@src/gates.rs`, which
`--merge-ready` runs, per `design@gates@merge-checks-behind-one-flag`, asks whether the base the
project passes is an ancestor of `HEAD`, by `git merge-base --is-ancestor`, and a check that asks whether the range it lists is complete, as
`issue@git@a-shallow-clone-shortens-the-range-commits-judges` needs, asks the same kind of question. So does
`commits` asking git for the merge base of the base and the newest commit it judges, where the
branch whose SHAs it refuses starts, per `design@check@branch-shas-are-refused`.

A complete history scan would grow with the project on every run.
Even a comparison against one earlier tag would make a routine check
depend on the availability and meaning of that tag. Shallow clones,
rewritten tags and imported squashes would each need separate handling.

The nearest rival is a check that a released section of a changelog equals its content at the
version's tag. Its comparison with the tag reads history before the branch. The owner reported the
value of that check relatively low, believing that any review would flag a released section
changed in content easily, even without being asked to watch for that case: a judgement of expected use, open
to challenge. A narrower rival that
compares within the branch alone, and reports a released section the branch changes, cannot tell a
rewording that keeps the meaning from a change of the content that
`design@knowledge-architect@changelog-section-fixed-at-release` refuses: no comparison of bytes or
of sets tells the two apart.

## A project-relative path that a tool prints is spelled with `/` on every system `subject:printed-paths-with-slashes`

A project-relative path that a tool of knowledge-architect prints, or writes in a repair it
suggests, is spelled with `/` on every system the tools run on, per
`design@knowledge-architect@platforms-served`, whatever call prints it. That the path is
project-relative is what decides. An absolute path, or one the user gave, is printed as the system
writes it, and a manifest row or a listed
name that the model refuses is printed as it was written. Which function spells such a path, and in
which crates, is `design@knowledge-architect@a-printed-path-is-spelled-where-it-is-printed`.

A reference and a markdown link are spelled with `/`, and a path that Rust joins holds `\` on Windows. So
a repair such as `path@<anchor>@<dir>\<file>`, followed there, passes the check there and fails it on
Linux. A test that compares a printed text fails where the two spellings mix, so the gates on Windows
hold the rule for each text a test reads.

## An operation stated in git's own terms is a function of the library, however many git commands it takes, and a step that decides for a tool's matter is the tool's, however many tools share it `subject:an-operation-in-git-s-terms-is-the-library-s`

The library models operations on a repository, each stated in git's own terms: the paths, objects,
commits, refs and index it reads or writes. Such an operation is one function of the library
however many git commands it takes, as `snapshot_entries` reads the tree git's index would commit
through several git commands; rewording a commit's message, or folding a fixup commit into the commit it
fixes, would be one too. A step that decides for the matter a tool works on, such as which
commits to fold or what a check of the result must find, is the tool's, composed from those
operations, however many tools share it: the library holds no function that chooses which commits
a tool folds.

The crate's interface changes for reasons of its own, a git question that another tool needs and the
checker does not among them, per `design@knowledge-architect@git-crate`; so what admits a function
is what it says of a repository, never which tool calls it. The nearest rival, an operation that
enters the library once a second tool needs it, loses to this: under a count of tools the same
operation changes its home when a tool is added, with no change to the operation, so the design and
the code move after the fact.

## What may a tool replace in a project? `subject:a-tool-s-writes-lose-nothing-the-project-wrote`

A contributor trying a tool for the first time may have no recovery
point. For instance, `init --vcs none` can run outside a repository.
A mutation can start with uncommitted edits. A list of overwritten
files after the operation could identify the loss without providing
any way to recover the work.

### Protect project work when a tool changes state `principle:protect-project-work`

Identify who owns the affected material, what the requested operation
allows the tool to replace and what recovery would cost. A committed
copy can make a mistake cheap to repair. Check whether it contains
the work at risk. An uncommitted edit may exist only at the destination.

For generated material, distinguish the sources contributors maintain
from the outputs regeneration replaces. Make the boundary clear while
someone can still move a direct edit into the sources.

Validate the destination and inputs before writing. Recheck mutable
facts where a stale observation could cause loss. If ownership or the
scope of replacement is unclear, preserve the material and surface
the uncertainty. Only the owner can authorise irreversible loss of
project work. Check what the owner has already authorised before
asking again.

A verified slot can be reset after release. Its holder agreed to give
up the checkout contents. That agreement says nothing about a similar
directory of unknown origin or a report kept separately for the caller.

### Where the project entrusts content to a command

Within its declared operating conditions, a command preserves the
project's own content outside the intended edit. If it would overwrite
or remove that content, it refuses before its first write or keeps what
stands and reports it. See
`design@knowledge-architect@shipped-tool-operating-condition-is-an-ask`.

An untracked file can hold the only copy of someone's work. An ignore
rule changes what Git lists. It gives a tool no permission to discard
the file. Look for an agreement covering that particular destination.

Three cases call for different evidence.

| What might be replaced | What establishes the boundary |
| --- | --- |
| Generated output | The project gave the generator these destinations. Direct edits may still exist only in the output. See `design@check@index-takes-no-dry-run` for warning contributors before repair. |
| A run's own output | The current contents still belong to that run. Someone else may have edited them since the write. |
| A reusable checkout | The tool identified its own slot and verified release under the pool's disposal policy. A path or prefix alone cannot establish that. |

### How the boundary differs by operation

- **Adoption.** Keep existing handwritten documents. Preserve project
  prose and the files of an older installation during setup. See
  `design@create@init-keeps-existing-files` and `design@create@setup-ownership`.
  Adding a component preserves the rest of the manifest under
  `design@create@component-manifest-edit`.
- **Generation.** `generate` and `check --fix` can replace generated
  content. The latter also has to distinguish a mechanical repair from
  a choice the contributor must make. See `design@check@safe-fix-definition`.
- **Mutation.** Restore the original file only over the mutant the
  run wrote. See `design@mutate@restore-by-comparison`.
- **Slot reuse.** Verify the slot and its lease before resetting a
  released checkout. Keep its assigned build cache and leave the
  attempt's separate scratch space intact. See
  `design@worktree-pool@release-relinquishes-the-slot` and
  `design@worktree-pool@take-deletes-no-scratch`.
- **Pruning.** Only the owner can authorise pruning. Besides eligible
  free slots, pruning can remove scratch for old takes without leases.
  Scratch can hold the only copy of a report. See
  `design@worktree-pool@slot-pruning`.
- **Feature worktrees.** A failed creation can remove what that run
  made. Reusable slot disposal rules give no permission to reclaim a
  feature worktree or its branch. See
  `design@worktree-pool@feature-worktree-verb` and
  `design@worktree-pool@a-failed-feature-run-leaves-nothing-of-its-own`.

## When can a resource pass to the next user? `subject:resource-handoff`

A caller can receive a useful result before the process that produced
it has finished. Conversely, an interrupted request can leave a
checkout in use even when the caller never received an answer.
Trusting the worker to cooperate cannot settle either question.

### Account for the resources our tools control `principle:managed-resource-lifetime`

Follow each resource from acquisition to release. Who can still use
it after success, interruption or a failed handoff? Identify what
establishes that the next user can safely take over. When that evidence
is missing, keep the resource out of reuse and explain what needs
investigation.

Leave permissions and isolation policy to adopters. Even trusted
workers can interfere with one another. A worker can return its report
while a child process is still writing into the checkout. Before
reassigning it, establish that the work using it has stopped.

### Which decision belongs to whom?

| Question | Who can settle it? |
| --- | --- |
| Execution permission | The operator and harness determine what a process can do in the chosen environment. |
| Decision authority | The project and owner determine who may decide to take the action. |
| Resource responsibility | Whoever hands a process or checkout on accounts for its use, through handoff and recovery. For a pool slot that is the session that launched the agents. The pool only knows who holds the lease. |

Order matters when recovering. Something can have been started and not yet
be visible. First make sure nothing can start any more, for example by ending
the agent that runs the commands, then look for what is running. In the
other order a check can find nothing a moment before something appears.

A separate report in the scratch space can remain useful after the lease of
the checkout ends.
