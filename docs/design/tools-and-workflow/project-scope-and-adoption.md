# Project scope and adoption

## Who do we build this for? `subject:built-for-rust-projects-developed-by-agents`

The owner builds knowledge-architect for their own Rust projects. They want to use "a single, common toolchain as
much as possible, because this allows me to centralize agentic instructions and mechanical tools, and be more
efficient in each of my projects". Anyone may use it for theirs. In
their words of 1 November 2026, "if they do not follow the above conditions, the checker and/or the workflow are not guaranteed to
function properly". The conditions they had named were a Rust project where agents do the work, with a linear history.

When we assessed before release 0.13 whether the methods serve our goals, the owner wanted them judged for their own projects first. We
noted where an outsider would struggle. The release was held only for instructions that mislead or work against a goal.

### Design for Rust projects developed by agents

`goal@rust-projects` includes projects with parts in other languages. The owner
sees extending it as "too much effort", for something built for personal projects.

A project with no Rust at all is not something "we officially support and cater to", in the owner's words. Write no setup
route or special handling for one. Nothing forbids using the tools there, at the project's own risk. An agent
wrote such a guide in December 2026 without knowing this, and we removed it.

What today's projects happen to need limits nothing. A supported use without a current user is still
supported, and a new convention need not suit every habit of the projects that exist.

### What if a project has little documentation, or a file in our way?

It can start with gaps. Recovering what an old project knows is its own responsibility, since the owner finds that
"far too hard to "provide"".

A project may already have a file at a path we require. Explain how to migrate it, and keep what it holds. That some project
could have one is no argument against a useful convention. This too is a rule of the owner.

### What can the shared methods rely on?

They can rely on our documentation structure and on the klarch tools. A method can send readers to a register, or
use a lookup to find affected decisions. A project still building its record may find the register empty.

A project may copy the methods and adapt them to work without that structure. The owner does not forbid it, and
"We certainly can't provide support to such a project". So a method needs no second way for a
project without the tools.

### Which tools stand alone?

| Tool | Why the owner wants it usable by itself |
| --- | --- |
| Gates | When agents write a project, its tests "get all over the place". In an earlier project "only the agents knew how to launch the test suite with all the correct requirements". |
| Mutation testing | They know of no other tool that does this, and it needs nothing else of ours. |
| Git history commands | They have klarch installed on most of their machines, and expect to use it in projects that do not follow the workflow. |

Two others were considered and dropped in December 2026. The owner doubts that the documentation model is usable without agents, since
"what makes it possible to maintain such a documentation is only agents". And a tool of a project does
not need our help to print its own instructions, because "a detailed --help would achieve that".

Check what each operation requires before you rely on it. A tool that stands alone can need less than the workflow does.

### Projects using the development workflow keep their work in Git `assumption:git-development`

Our workflow uses Git to identify revisions, compare changes, give each session a checkout and find
earlier material. The checker asks Git which files belong to the project.

The owner stated this condition "so that design would not get argued as wrong because it would not work outside
these conditions". It bounds what we have to think of. It does not say that other projects are
unwelcome. The owner would merge a contribution that lifts it, if it did not conflict with the rest.

If that happens, look again at how the checker finds files, and at planning, review, isolation of workers and historical
investigation. An independently useful tool can have narrower requirements.

### The ordinary development history is linear `assumption:linear-development-history`

We expect changes to reach the main branch one after the other. The procedures for integration and review
are written for that.

The owner stated this condition, and finds it debatable as a requirement. We have it because one uniform way of working saves writing the procedures again in each project.

An operation still has to check the range it works on. A rewrite can need commits with one parent each, whatever
the project usually does. A merge elsewhere in the repository need not matter to it. If merge-based development becomes
a use we support, look again at how we identify the changes under review, check their history and integrate them.

### How firm is the requirement of a linear history?

The owner prefers to work this way, and stated the condition for the same reason as Git. They find it the one debatable requirement among our
shared procedures for Git, gates and merging, and suggested an option in the manifest. See `issue@knowledge-architect@linear-history-could-be-an-option`.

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
two workers from using a checkout at once, as `design@worktree-pool@slot-lease` does. Conversely, making a worker
reliable cannot grant it access to a private dependency. Diagnose the
missing permission separately from a checkout that is still in use.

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
preserve. A review of the exchange can start with this session and its
agents. We can avoid asking every agent to maintain a
separate account of progress or reconcile its observations with every other
session in the checkout.

A long branch can span many such conversations. A discussion can move to
another session. Preserve what a successor needs and check which earlier
exchanges are actually available when reviewing the work. Neither duration
nor session identity establishes that the evidence is complete.

Revisit coordination, handoff and the search for past sessions if several main sessions
regularly have to direct the same change together, or if recovering earlier
work becomes a routine obstacle.

### What survives a change of coordinator?

Keep settled reasons in the project record and outstanding questions
in the working document where a successor can pick them up. Follow the
discussion across sessions when a review depends on what the owner
heard. The harness keeps the transcripts, and `klarch transcript` finds them
until it deletes them.

## What do we ship, and what stays in one project? `subject:shared-product-scope`

While working in one project the owner sets up a tool or a procedure that could serve the others. They want such
things generalised here, "so that they can start applying in my other projects when it makes sense".

### What is worth sharing

We ship a tool when it applies to developing software and keeping its knowledge in general, or to working with our
own tools. The owner gave that test in December 2026. They also recommend looking for tools that projects would otherwise each build from
scratch. In ordinary work that means noticing them, per `design@methodology@improvement-opportunities`.

Separate the mechanism or the method from the decisions and data of one project, which stay there. How a project numbers its versions
and publishes them is an example the owner gave.

### The owner decides what is taken in

A use in this repository, or a step in a method, is a reason to look at the wider value. It does not commit us to
shipping anything, and `goal@automate-recurring-tasks` says where such a tool would belong, not that we owe it. Changes to the intended audience and to the conditions of support need the owner too. So does
another harness, under `design@knowledge-architect@only-claude-code-and-codex-are-supported`. A new way to meet an existing requirement
can be decided on technical grounds.

### The way of working is shared too

The owner wants "how the work is done" to be "uniform and default behavior of target projects". Otherwise each project defines again how to use
Git, run the gates, merge, and share a checkout between sessions. That wish is `goal@common-development-workflow`, and
`issue@gates@rework-how-the-gates-are-started` holds what is missing.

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

## Who pays for work our product repeats? `subject:count-the-work-every-session-repeats`

A session can launch several agents with one narrow assignment each, and
every one still reconstructs the same project context. Conversely, asking an
owner to prepare that context by hand can make the operation look cheap while
adding work to every use. What the owner wants kept low is less the cost of one session
than "the work that every session will need to repeat at the start".

### Account for the recurring cost of our tools and workflow `principle:lifetime-cost-of-work`

Follow a task across sessions, workers and owners. Look for
investigations each session repeats, text that every session carries
and work someone has to do to prepare or interpret a result. When a change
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

### Make the limits of an answer visible to its caller `principle:answers-show-their-limits`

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

### What does whoever reports the result have to say?

No more than what the tool judged. To say what it looked at is not enough. A check can look at every citation and judge only whether each names something.
AGENTS.md asks for this in one sentence, under Verify.

There is no duty to check it at each commit. Such claims are rare, per `grounding@knowledge-architect@what-a-pass-hid`. The sentence is there because the owner fears that they could pile up, as each later agent
reads the claims of earlier ones, and because it applies to every tool. Nobody has seen that happen. Exact wording in the output reaches whoever reads the result, so the output comes first.

### When is it worth recovering a partial answer?

Try identifying what the missing input could change. If an unread
document could define a target, reporting a broken citation could
send someone to repair a correct reference. Establishing which
findings survive may require tracking dependencies across an entire
tree. Compare the value of those findings with the cost of making
that distinction reliably. A run can stop at the affected phase and
tell the caller which checks remain, as in
`design@check@phases-gate-the-report`.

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
in `design@methodology@an-unanswered-agent-asks-again-and-may-go-on`. What an open design discussion is about waits for the owner, and so does a consequential choice met while working alone, per `design@methodology@nothing-is-built-while-a-discussion-is-open`. Otherwise the agent can settle
the choice and explain its reasons while the owner's view remains
unknown. It holds the merge only where merging would reach users at once
or be costly to undo. In this repository nothing reaches users before a release, per
`design@knowledge-architect@blocking-jobs`.

A reserved decision still needs the owner's answer. A request to see
the result before integration also stands independently of who made
the decision. Merging first would take away the opportunity to
intervene that the owner explicitly requested.

## What do we ask of a project, and where do we say so? `subject:ask-a-project-only-what-we-rely-on`

A project that adopts our tools has to arrange a few things, such as an ignore rule for `target/`. Without the rule a command
refuses or gives a wrong answer. The skill that listed these things went away in December 2026, and for a while no page did.

### Something is asked when a tool or a method relies on it

A tool we merely offer asks nothing, and a project can drop it. Before December 2026 every tool that judges quality counted as an
ask once we shipped it. For a tool that nothing relies on, that was a label. A project without it lost nothing of how our tools work.

Explain an ask where the project meets it. A refusal that names the rule to add helps more than a page. Also add it to the
table in `path@methodology@src/handbook/bundle/setup-tools.md`, which is the one list an adopter sees. For instance `worktree`, the gate `clean` and the history
commands all need `target/` ignored. The first two name the rule when they refuse, and the reason is in
`design@worktree-pool@build-output-is-ignored`.

### The conditions under which a tool works are asks too

A history rewrite can expect that nobody else is writing the refs it rewrites. The owner distinguishes such a condition from what we
assume about owners. Agents use the tools, "Hence the agents doing the work can follow it. They can't have any impact on
how the owner chooses to act though."

There is no list of conditions that holds for every tool. Whether a tool has to cope with something that changes while it runs is, for
the owner, "something to decide per component and feature we (or a target project) ship". An agent once drafted a common one, that no other process changes refs, the index or files. The worktree pool, which exists for several agents
in one clone, would have been outside its own conditions.

When a reviewer finds a failure outside the stated conditions, ask whether ordinary use reaches it. The conditions may have excluded
something we meant to support. If the intended use is unclear, ask the owner.

### Check it by a program where that is cheaper and cannot be fooled

An ask belongs in `check` "if it is easier to check mechanically than by an agent reviewing the project", in the
owner's words. Whether a project offers `cargo x mutate` cannot be checked that way, because "There are too many possible
shapes" and any check could be escaped. An agent sees it by reading in five seconds.

The rules that `check` enforces are one ask together, which is to use it and repair what it reports. The owner did not want them listed one by one.

### When does someone read the others?

At adoption, and when a new version adds one, which its changelog says under Migration. `init` arranges most of them for a new project. Nobody looks again in
between. An agent proposed it so, and we know of no ask that lapsed. The point of use is a good place for one that can.
