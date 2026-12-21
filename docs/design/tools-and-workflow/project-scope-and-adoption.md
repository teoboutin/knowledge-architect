# Project scope and adoption

## Distinguish the development workflow from independently useful tools `subject:development-scope`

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

### Projects using the development workflow keep their work in Git `assumption:git-development`

Our development workflow relies on Git to identify revisions, compare
changes, provide independent checkouts and recover earlier material.
A project without Git would need other means of supplying those capabilities.

File discovery also depends on Git. The checker needs to know which
files the project tracks even when an ignore rule matches them.
If we take on a project without Git, revisit that selection alongside
planning, review, worker isolation and historical investigation.
An independently useful tool can have narrower requirements.

### The ordinary development history is linear `assumption:linear-development-history`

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

### Which guarantee does a caller have?

A project can produce linear history by squashing. Here we also want
reviewers to be able to follow the individual contributions after
integration. Our ruleset requires a pull request and we use rebase
merge for the reasons in `design@knowledge-architect@rebase-merge-alone`.
Even that policy gives a rewrite tool no guarantee about the ancestry
of an arbitrary range a caller selects.

### Routine agent operations can proceed independently `assumption:routine-agent-access`

We expect adopters to provide working conditions in which agents can
investigate, edit and verify software without waiting for a person to
authorize every routine operation. Owners choose the permissions and
isolation appropriate to their environment.

Delegated investigations and unattended mechanical steps rely on this
condition. If routine operations regularly stop for intervention, examine
the environment and the access the operation actually requires. Consider
whether the operation asks for more access than its purpose warrants.

### What remains our responsibility?

A project can permit routine operations and still expect us to prevent
two workers from using a checkout at once. Conversely, making a worker
reliable cannot grant it access to a private dependency. Diagnose the
missing permission separately from a failure to release resources.
See `design@knowledge-architect@resource-handoff`.

## Who brings the work together across a handoff? `subject:work-coordination`

A reviewer needs to find the discussion that settled a choice. A
successor needs to know which questions remain open. Asking an agent
to maintain a second account of every step adds work and leaves both
readers having to establish whether that account is still accurate.

### One main session usually coordinates a piece of work `assumption:main-session-coordination`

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

### What survives a change of coordinator?

Keep settled reasons in the project record and outstanding questions
in the working document where a successor can pick them up. Follow the
discussion across sessions when a review depends on what the owner
heard. The journal preserves observations independently of progress
through the work. See `design@journal@passive-observations` for what
it collects and `design@journal@review-scope` for what reaches a reviewer.

## The owner sets supported scope and decides which capabilities to share `subject:shared-product-scope`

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

### Design for adopting projects and account separately for developing klarch itself `principle:start-from-adopter-needs`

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

## Who pays for work our product repeats? `subject:recurring-work`

A single command can launch several paid workers. Giving each one
a narrow assignment can still make every worker reconstruct the
same project context. Conversely, asking an owner to prepare that
context by hand can make the operation look cheap while adding work
to every use. The interface alone reveals little about the cost.

### Account for the recurring cost of our tools and workflow `principle:lifetime-cost-of-work`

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

### When does repetition buy something?

A reviewer clarifying a finding can use the investigation already
undertaken. A reader assessing whether a plan stands on its own
needs to encounter it without the discussion that produced it.
Providing that reader the author's conclusions could save time
by concealing exactly the gap the review should reveal.

## What can a caller conclude from a result? `subject:limits-of-an-answer`

A search can finish successfully over the wrong revision. A reviewer
can stop early after producing a decisive counterexample. A caller
who sees only success or failure can accept a misleading answer in
the first case and discard useful evidence in the second.

This problem crosses interfaces. A library may distinguish an empty
selection from a failed read while a command renders both as an empty
list. Follow the answer to the person or agent making the decision.

### Make the limits of an answer visible to its caller `principle:incomplete-verification`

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

### When is it worth recovering a partial answer?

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

## What can an agent overlook when using a tool or method? `subject:attention-after-automation`

### A tool can do exactly what it promises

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

### What if there was no previous procedure?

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

### Preserve opportunities for judgement in tools and methods `principle:preserve-opportunities-for-judgement`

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

### What should survive simplification?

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

## Reserve publication and irreversible actions separately from ordinary integration `subject:owner-reservations`

For this repository the owner permits feature pushes and integration after
the required checks and independent scrutiny. A push can be reversed in the
repository, but an irreversible effect it triggers still needs authority.
In particular the owner must authorize publication separately. See
`design@knowledge-architect@publish-after-merge`. Check for a more specific
reservation before acting. Access to a machine or service cannot establish
who can decide.

### When does an unanswered question delay integration?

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

## State what an adopter must supply where the dependency arises `subject:ask-by-reliance`

Distinguish two sources of requirements. The owner chooses the supported
scope. An individual tool or method can also rely on a condition without
which it fails or gives an unreliable answer. Identify which use depends
on it, whether another supported route works without it, and why we rely
on it. Explain it where the adopter makes that choice. This avoids
silently imposing a particular tool's prerequisites on every project.

## Check a prerequisite mechanically when doing so can settle it cheaply `subject:ask-checked-where-cheaper`

Prefer a mechanical check where the property matters, checking costs less
than repeated reading and the result actually establishes the property.
Otherwise explain what remains for a contributor to examine. A command
with an expected name may do something else. Its presence alone cannot
establish which tests the project runs. Some checks belong at the point
of use because their answer can change after setup.

## Keep durable knowledge with the project `subject:the-record-lives-in-the-repository`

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

## Repair an intended reference with a checked form `subject:plain-text-is-no-repair`

When a finding identifies an intended pointer, use the appropriate reference,
repair its target or remove the unsupported claim. Removing the backticks
alone can hide the problem forever. Use a placeholder in an illustration,
a planned path in a plan for future work, or an external path for material
outside the tree. Ordinary explanatory prose needs no artificial reference.

Where the grammar cannot express a necessary pointer, keep a checked
reference to the tracking issue beside the plain wording. Preserve exact
spelling where it is evidence under `design@methodology@plain-text-exceptions`.
Material outside the walk supplies no checked connection.
