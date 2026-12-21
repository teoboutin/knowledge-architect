# knowledge-architect design: What the tools and the workflow hold to together

## 7. What the tools and the workflow hold to together `group:7-what-the-tools-and-the-workflow-hold-to-together`

### A printed project-relative path is spelled where it is printed, not where it is joined `##a-printed-path-is-spelled-where-it-is-printed`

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

**Relies on:**

- `design@knowledge-architect@printed-paths-with-slashes`
- `design@knowledge-architect@an-operation-in-git-s-terms-is-the-library-s`

### An ask the checker does not check is read at adoption and at each pin move, by no standing audit `##ask-read-at-adoption-and-at-its-pin-move`

Verify the prerequisites that `design@knowledge-architect@ask-checked-where-cheaper` leaves to
reading at adoption and again at each pin move. Setup reads the configuration
and consumer record. Crossed Migration entries identify changed requirements
under `design@knowledge-architect@changelog-the-pin-reads`. An unchanged
requirement can also lapse while a project stays on one version.

The two occasions over a standing audit axis that verifies every ask again: the session ranked the
reading such an axis costs in every audit above the cost of an ask that lapses after adoption
unseen, which no goal ranks.

**Relies on:**

- `design@knowledge-architect@ask-checked-where-cheaper`
- `design@knowledge-architect@changelog-the-pin-reads`

### Why do operating conditions differ between tools? `##no-root-operating-condition`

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

### State the operating conditions of each tool where it relies on them `##shipped-tool-operating-condition-is-an-ask`

When absence of a condition can make a tool give an unreliable result,
state that dependency in the tool's design and make it discoverable at
setup or before use. A history rewrite requires ancestry checks even
when ordinary development is linear. A statement about typical projects
cannot establish that a particular range is safe.

**Relies on:**

- `design@knowledge-architect@ask-by-reliance`

### How can tools agree across different projects? `##agreement-across-tools`

Our checkout exercises one combination of conventions. A command
that assumes every project uses our Cargo alias could agree with
the handbook here even if it never consulted the manifest. Two tools
that both read the manifest can still interpret the same declaration
differently. Varying the project exposes the first problem. Following
a fact through several operations can expose the second.

#### Derive project-specific answers from declared inputs `principle:declared-project-inputs`

Identify which facts vary between adopting projects. Trace each
to a declaration, an observation of the project or a documented
default. Try an adopter whose layout or command differs from ours.
Does the answer follow that project's inputs?

For generated material, identify the inputs needed to reproduce it.
A contributor using a different checkout should be able to tell why
their result differs. Check for incidental dependencies on the working
directory, local configuration or files outside the selected revision.

#### Give each answer one authoritative computation `principle:one-computation-per-answer`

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

#### Where can the answers legitimately differ?

A contributor checking whether generated instructions are current
and one deciding whether to repair them need the same comparison.
Writing the exact bytes into Git's index poses a different question.
See `design@check@generated-text-compared-without-line-endings`.

Several interfaces can offer the same comparison. Whether another
interface would help depends on where contributors need it and what
they can already do there. The cost of maintaining two interpretations
arises even behind a single interface if different paths compute
the answer independently.

### The base of a project's branches is one manifest key, `[project] base`, which every tool that needs it reads `##the-branch-base-is-one-project-key`

The revision a project's branches are cut from and merge into is one key of the manifest,
`[project] base`, which `model` parses and refuses where it is empty, opens with `-` or holds
whitespace, and which every tool that needs the base reads: the history commands, per
`design@history@range-and-base`, and `commits`, for the branch whose SHAs it refuses, per
`design@check@branch-shas-are-refused`. One key states one fact of the project; a key in the table
of each tool that reads it would leave a project to keep them equal by hand.

### The base key names a whole revision, and a project names its remote alike in every clone `##the-base-key-names-a-whole-revision`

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

**Relies on:**

- `design@knowledge-architect@the-branch-base-is-one-project-key`

### No check and no gate reads the history before the base of the branch it judges `##no-history-beyond-the-branch`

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

### A project-relative path that a tool prints is spelled with `/` on every system `##printed-paths-with-slashes`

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

### An operation stated in git's own terms is a function of the library, however many git commands it takes, and a step that decides for a tool's matter is the tool's, however many tools share it `##an-operation-in-git-s-terms-is-the-library-s`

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

### What may a tool replace in a project? `##a-tool-s-writes-lose-nothing-the-project-wrote`

A contributor trying a tool for the first time may have no recovery
point. For instance, `init --vcs none` can run outside a repository.
A mutation can start with uncommitted edits. A list of overwritten
files after the operation could identify the loss without providing
any way to recover the work.

#### Protect project work when a tool changes state `principle:protect-project-work`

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

#### Where the project entrusts content to a command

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

#### How the boundary differs by operation

- **Adoption.** Keep existing handwritten documents. Preserve project
  prose and verified legacy bytes during setup. See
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

### When can a resource pass to the next user? `##resource-handoff`

A caller can receive a useful result before the process that produced
it has finished. Conversely, an interrupted request can leave a
checkout in use even when the caller never received an answer.
Trusting the worker to cooperate cannot settle either question.

#### Account for the resources our tools control `principle:managed-resource-lifetime`

Follow each resource from acquisition to release. Who can still use
it after success, interruption or a failed handoff? Identify what
establishes that the next user can safely take over. When that evidence
is missing, keep the resource out of reuse and explain what needs
investigation.

Leave permissions and isolation policy to adopters. Even trusted
workers can interfere with one another. A worker can return its report
while a child process is still writing into the checkout. Before
reassigning it, establish that the managed work has stopped.

#### Which decision belongs to whom?

| Question | Who can settle it? |
| --- | --- |
| Execution permission | The operator and harness determine what a process can do in the chosen environment. |
| Decision authority | The project and owner determine who may decide to take the action. |
| Resource responsibility | The tool managing a process or checkout must account for its use through handoff and recovery. |

For a managed attempt, even recovery after the runner disappears must
account for a worker that could still start. See
`design@execution@worker-scope` for the ordering that closes that race
and `design@execution@attempt-lease` for the evidence of checkout
ownership. A separate report in the attempt's scratch space can remain
useful after that lease ends.

## Project scope and adoption `group:project-scope-and-adoption`

### Distinguish the development workflow from independently useful tools `##development-scope`

Design the workflow for agents and owners maintaining primarily Rust and
Cargo projects, including mixed-language builds. A compatible extension can serve
other projects. The absence of a current user alone cannot establish that
a supported use can safely disappear.

Let existing projects start with gaps in their documentation. They decide
how to recover missing knowledge and assess the result. An existing file
at a required path can make adoption work necessary. Explain how to migrate
it and preserve the adopter's bytes. A hypothetical collision alone cannot
veto a useful convention.

The gates and mutation libraries have independent consumers. The CLI
also offers history operations without a knowledge-architect manifest.
Check each operation's requirements before relying on it.

#### Projects using the development workflow keep their work in Git `assumption:git-development`

Our development workflow relies on Git to identify revisions, compare
changes, provide independent checkouts and recover earlier material.
A project without Git would need other means of supplying those capabilities.

File discovery also depends on Git. The checker needs to know which
files the project tracks even when an ignore rule matches them.
If we take on a project without Git, revisit that selection alongside
planning, review, worker isolation and historical investigation.
An independently useful tool can have narrower requirements.

#### The ordinary development history is linear `assumption:linear-development-history`

We expect changes to reach the main branch in a linear sequence. This lets
us design the ordinary integration and review procedures around that sequence.

Some operations have stricter requirements on the particular range they
handle. For example, rewriting a sequence of commits can require each commit
to have exactly one parent even where an inspection tool can read a merge.
Each operation needs to establish the conditions it relies on before it
changes history.

If merge-based development becomes a use we want to support, reexamine
how we identify the changes under review, check their history and prepare
them for integration. A merge elsewhere in the repository need not affect
those operations.

#### Which guarantee does a caller have?

A project can produce linear history by squashing. Here we also want
reviewers to be able to follow the individual contributions after
integration. Our ruleset requires a pull request and we use rebase
merge for the reasons in `design@knowledge-architect@rebase-merge-alone`.
Even that policy gives a rewrite tool no guarantee about the ancestry
of an arbitrary range a caller selects.

#### Routine agent operations can proceed independently `assumption:routine-agent-access`

We expect adopters to provide working conditions in which agents can
investigate, edit and verify software without waiting for a person to
authorize every routine operation. Owners choose the permissions and
isolation appropriate to their environment.

Delegated investigations and unattended mechanical steps rely on this
condition. If routine operations regularly stop for intervention, examine
the environment and the access the operation actually requires. Consider
whether the operation asks for more access than its purpose warrants.

#### What remains our responsibility?

A project can permit routine operations and still expect us to prevent
two workers from using a checkout at once. Conversely, making a worker
reliable cannot grant it access to a private dependency. Diagnose the
missing permission separately from a failure to release resources.
See `design@knowledge-architect@resource-handoff`.

### Who brings the work together across a handoff? `##work-coordination`

A reviewer needs to find the discussion that settled a choice. A
successor needs to know which questions remain open. Asking an agent
to maintain a second account of every step adds work and leaves both
readers having to establish whether that account is still accurate.

#### One main session usually coordinates a piece of work `assumption:main-session-coordination`

In the owner's experience, most ordinary investigations, design discussions
and changes fit within one main conversation. It can span interruptions and
context compactions. Several sessions may work in parallel on separate
questions, and each can delegate to independent workers.

That gives a piece of work a natural point of coordination. The main agent
can bring questions to the owner, combine findings and decide what to
preserve. The journal can start with this session and its workers. Most
reviews can begin there too. We can avoid asking every agent to maintain a
separate account of progress or reconcile its observations with every other
session in the checkout.

A long branch can span many such conversations. A discussion can move to
another session. Preserve what a successor needs and check which earlier
exchanges are actually available when reviewing the work. Neither duration
nor session identity establishes that the evidence is complete.

Revisit coordination, handoff and journal discovery if several main sessions
regularly have to direct the same change together, or if recovering earlier
work becomes a routine obstacle.

#### What survives a change of coordinator?

Keep settled reasons in the project record and outstanding questions
in the working document where a successor can pick them up. Follow the
discussion across sessions when a review depends on what the owner
heard. The journal preserves observations independently of progress
through the work. See `design@journal@passive-observations` for what
it collects and `design@journal@review-scope` for what reaches a reviewer.

### The owner sets supported scope and decides which capabilities to share `##shared-product-scope`

Look for recurring work that we can do better once across projects.
Separate reusable mechanisms and methods from local decisions, data and
conventions. Keep project particulars with the adopter. The owner decides
whether and when to take a capability into this product. A task in a
method or a use in this repository is a reason to investigate its wider
value. It does not by itself commit us to shipping it.

Only open support for another harness when the owner initiates that work.
See `design@knowledge-architect@supported-clients` for current support.
Changes to the intended audience and conditions of support need the owner's
direction. A new means of meeting an existing requirement can be decided on
technical grounds.

#### Design for adopting projects and account separately for developing klarch itself `principle:start-from-adopter-needs`

When our own development exposes a problem, ask which adopting projects
would encounter it, under what conditions and how often. Compare the cost
of changing the shared product with adapting our own development practices.
Check the converse too. Could an adopter achieve the result without our
access to internal tools, source code and knowledge of the implementation?

For example, we might change the format of local execution state while
another worktree is still using the previous format. Where adopters can
schedule upgrades between undertakings, the two versions need never
operate on the same unfinished work. Coordinating our own work on
incompatible changes can spare every adopter the cost of machinery for
migrating unfinished operations.

### Who pays for work our product repeats? `##recurring-work`

A single command can launch several paid workers. Giving each one
a narrow assignment can still make every worker reconstruct the
same project context. Conversely, asking an owner to prepare that
context by hand can make the operation look cheap while adding work
to every use. The interface alone reveals little about the cost.

#### Account for the recurring cost of our tools and workflow `principle:lifetime-cost-of-work`

Follow a task across sessions, workers and owners. Look for paid
launches, investigations each session repeats and work
someone has to do to prepare or interpret a result. When a change
saves one participant effort, check where that work went.

Try a maintained operation for predictable steps. For a follow-up
question, compare continuing an investigation, reusing an earlier
result after checking its applicability and commissioning a fresh
reading. Which choice preserves the evidence the next person needs?

Keep independent scrutiny where a second reader could challenge
the first reader's assumptions. Check whether a saving today would
make a failure harder to diagnose or a decision harder to revisit.

#### When does repetition buy something?

A reviewer clarifying a finding can use the investigation already
undertaken. A reader assessing whether a plan stands on its own
needs to encounter it without the discussion that produced it.
Providing that reader the author's conclusions could save time
by concealing exactly the gap the review should reveal.

### What can a caller conclude from a result? `##limits-of-an-answer`

A search can finish successfully over the wrong revision. A reviewer
can stop early after producing a decisive counterexample. A caller
who sees only success or failure can accept a misleading answer in
the first case and discard useful evidence in the second.

This problem crosses interfaces. A library may distinguish an empty
selection from a failed read while a command renders both as an empty
list. Follow the answer to the person or agent making the decision.

#### Make the limits of an answer visible to its caller `principle:incomplete-verification`

Start with the conclusion a caller might draw. Work backwards to the
observations needed to support it. Distinguish three questions when
designing the result and the way each caller presents it.

| Question | What the caller needs to know |
| --- | --- |
| Execution | Did the operation finish? If it stopped, what happened and what could the caller do about it? |
| Coverage | Which inputs, revisions and cases did it actually examine? What did it skip or fail to read? |
| Validity | Which conclusions does the evidence support? What remains uncertain even with complete coverage? |

Try removing a necessary observation. Make the gap visible wherever
someone might rely on the answer. Withhold conclusions that need the
missing evidence. When practical, preserve findings that still stand
on their own and explain what supports them.

| Observation | What remains established | What remains open |
| --- | --- | --- |
| A reviewer reproduces a defect before being interrupted. | The reproducer demonstrates the defect under the tested conditions. | What else the unfinished review might have found. |
| A Git query for changes fails before returning any paths. | The query failed. Its diagnostic can help the caller choose a repair. | Whether the change set is empty. |
| A checker reads only part of the promised input. | A violation provable from one file alone can still be reported. | Whether the whole tree passes. An unread file might also define a seemingly missing target. |

#### When is it worth recovering a partial answer?

Try identifying what the missing input could change. If an unread
document could define a target, reporting a broken citation could
send someone to repair a correct reference. Establishing which
findings survive may require tracking dependencies across an entire
tree. Compare the value of those findings with the cost of making
that distinction reliably. A run can stop at the affected phase and
tell the caller which checks remain, as in
`design@knowledge-architect@phases-gate-the-report`.

A deliberate limit also matters after a successful run. For the scope
of the checker's verdict see `design@check@meaning-of-a-pass`.

### What can an agent overlook when using a tool or method? `##attention-after-automation`

#### A tool can do exactly what it promises

A contributor repairing references by hand has repeated occasions
to notice what their authors inferred. Automating the edits could
free attention for examining those inferences. It could also leave
the contributor with no occasion to see them. An agent entering a
project for the first time may know the operation only through our
instructions and the answer the command returns.

Consider replacing an owner commitment with advice. A tool could
correctly redirect every citation while a passage elsewhere still
claims the project owes a particular feature. We encountered the
mistaken inference in `design@methodology@maintaining-affected-knowledge`.
The example illustrates what an automatic rename could hide. It
also occurred without such a tool.

#### What if there was no previous procedure?

A new capability can give an agent its first understanding of the
task. Start from the question the agent wants answered. A tool can
collect the references it recognises and group them by subject.
An agent investigating the impact of a change could reasonably
read an empty list as evidence that nobody depends on the claim.
A contributor may have relied on it without writing a citation.

Providing the lookup saves each contributor from having to learn
how to find every recognised spelling. Keep that benefit. Identify
the scope of the answer where the agent receives it and help the
agent investigate uses outside that scope. Asking the agent to
confirm that it considered every use would add little evidence.

#### Preserve opportunities for judgement in tools and methods `principle:preserve-opportunities-for-judgement`

For a new operation, imagine an agent seeing a successful result.
What question might it reasonably think is settled? Compare that
with what the operation establishes. If the difference matters,
show what remains to be judged while the agent can still act on it.

When automating an operation or shortening a method, walk through
what an agent would previously have seen. Which observations could
have prompted a question that still matters? Where will the agent
encounter them now?

If a step can disappear, keep the benefit of the simplification.
Where a judgement remains, make the occasion to exercise it clear
and give the agent access to the relevant evidence at that point.

Before adding a gate, refusal or mandatory step, identify what
would go wrong if the operation remained available without it. Could
the tool expose the risk when it arises and leave the choice open?
Demand stronger reasons as the recurring cost grows or the requirement
rules out more legitimate uses.

When a precaution applies rarely, ask which tool first knows enough
to recognise the situation. Can it explain the risk and how to proceed
before the user incurs it? Keep enough guidance earlier for choices
people must make before invoking the tool or when working without it.
A confirmation flag earns its cost only if the pause helps someone
make a consequential choice.

For example, a tool could update every citation after a rename. Show
how to find the passages that relied on the original claim while
the author can still compare them with it.

#### What should survive simplification?

Compare three questions when designing the operation and its guidance.

| Question | What the answer helps us design |
| --- | --- |
| Did the operation cover its stated scope? | Make skipped files and incomplete results visible. |
| What conclusion does the result support? | Describe what changed precisely enough that a caller can judge what remains uncertain. |
| What might the caller no longer think to examine? | Provide an occasion and a route to examine it. A preview could group incoming references by the explanations that contain them. |

The same risk arises when shortening a method. Removing a requirement
to list every affected entry can save considerable work. If the list
was the only prompt to look beyond edited files, teach the contributor
how to recognise a change with wider consequences. Asking for an
acknowledgement would tell a reviewer little about which consequences
the author missed.

### Reserve publication and irreversible actions separately from ordinary integration `##owner-reservations`

For this repository the owner permits feature pushes and integration after
the required checks and independent scrutiny. A push can be reversed in the
repository, but an irreversible effect it triggers still needs authority.
In particular the owner must authorize publication separately. See
`design@knowledge-architect@publish-after-merge`. Check for a more specific
reservation before acting. Access to a machine or service cannot establish
who can decide.

#### When does an unanswered question delay integration?

Asking for advice on a delegated choice can help the owner shape the
result. If asking alone suspended delegation, a contributor could
avoid a delay by withholding a useful question. Keep the distinction
in `design@methodology@fork-choice-in-weak-form`. The agent can settle
the choice and explain its reasons while the owner's view remains
unknown.

A reserved decision still needs the owner's answer. A request to see
the result before integration also stands independently of who made
the decision. Merging first would take away the opportunity to
intervene that the owner explicitly requested.

### State what an adopter must supply where the dependency arises `##ask-by-reliance`

Distinguish two sources of requirements. The owner chooses the supported
scope. An individual tool or method can also rely on a condition without
which it fails or gives an unreliable answer. Identify which use depends
on it, whether another supported route works without it, and why we rely
on it. Explain it where the adopter makes that choice. This avoids
silently imposing a particular tool's prerequisites on every project.

### Check a prerequisite mechanically when doing so can settle it cheaply `##ask-checked-where-cheaper`

Prefer a mechanical check where the property matters, checking costs less
than repeated reading and the result actually establishes the property.
Otherwise explain what remains for a contributor to examine. A command
with an expected name may do something else. Its presence alone cannot
establish which tests the project runs. Some checks belong at the point
of use because their answer can change after setup.

### Keep durable knowledge with the project `##the-record-lives-in-the-repository`

Keep the maintained record, including open issues and active plans, in
versioned files. Commit history can retain useful context after a plan
leaves. A contributor can search one checkout offline, check citations,
read the record that accompanied an older revision and move the project
without managing a second service. Opening an issue can therefore require
a branch and review. We accept that cost. Reconsider storage if important
material becomes too large for this arrangement.

Discussion can take place elsewhere. Keep the outcome and the reasoning
future contributors need in the project. Temporary operational evidence
can remain local.

### Repair an intended reference with a checked form `##plain-text-is-no-repair`

When a finding identifies an intended pointer, use the appropriate reference,
repair its target or remove the unsupported claim. Removing the backticks
alone can hide the problem forever. Use a placeholder in an illustration,
a planned path in a plan for future work, or an external path for material
outside the tree. Ordinary explanatory prose needs no artificial reference.

Where the grammar cannot express a necessary pointer, keep a checked
reference to the tracking issue beside the plain wording. Preserve exact
spelling where it is evidence under `design@methodology@plain-text-exceptions`.
Material outside the walk supplies no checked connection.
