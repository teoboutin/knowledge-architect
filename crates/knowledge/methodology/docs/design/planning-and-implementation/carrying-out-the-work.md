# Carrying out the work

Who implements a design, what a repair or a find along the way adds to the contribution, how one task can improve the next, what others can rely on meanwhile, and how the finished branch looks.

## What goes wrong when a brief replaces the design? `subject:whether-to-hand-implementation-to-an-agent`

An agent that receives a piece of work receives a brief, and the brief carries the design only in part.

### We advise on investigation, and not yet on implementation

The handbook says when to delegate an investigation. It says nothing of the kind about implementation. The primer of version 0.12 recommended
keeping that with the main session. Whether to bring the advice back is open in
`issue@methodology@cost-of-implementation-delegation`. Below is what we know for whoever decides.

### Dividing the work can cost more than it saves

For a while our methods handed much of the work to agents so that the
main session could keep its context for design. The owner reported
unexpected results under that arrangement. A piece of work that one
session carried itself went faster than most. They suspected three
costs. The brief came close to the work it described, the worker had to
investigate the subject again, and the main session then had to check
what came back. None of these was measured. See the owner reports in
`grounding@methodology@what-the-owner-reported-about-the-old-workflow`.

Implementation is particularly exposed. Whoever writes the code meets
choices the design never anticipated and needs its reasons to resolve
them.

### What seems to run well apart

A piece runs well apart when its result matters and the reading behind it does
not. A survey fits, as does a search through history. Independent pieces
of that kind can run together. See
`design@methodology@delegating-investigations`. A review runs apart for
another reason. Its value comes from a reader who did not make
the choices.

Implementation might fit when the design is settled, the plan carries its
reasons and the main session can check the result without reconstructing
the whole discussion. The boundary then has to follow the changes. In one
repair, agents each owned a separate set of files. Five items came back
because they needed a file that belonged to another agent. See
`issue@methodology@how-parallel-work-is-partitioned-among-agents`.

### What a session pays when it does the work itself

It fills its context sooner, pays more for each later turn and compacts more often. The owner reported in December 2026
that quality mostly survived a compaction by then. If compactions start to lose design decisions, that changes the balance.

## When does a repair introduce a new decision? `subject:repair-decisions`

### A repair can change what nobody thought to examine

An earlier review method sent changes to recorded decisions back to
reviewers while allowing changes in executable behaviour to pass
without further code review. The November 27, 2026 changelog checks
retrospective (W1) reports that a fresh reading of repaired or moved
code caught a writer silently dropping a crate's entries. The changelog
command retrospective (W1) reports five failures on accepted inputs
after a repair. See the changelog checks intake analysis under
docs/retrospective-reports at 1c59b37d8^ in this repository. The
v0.12.0 issue a-review-repair-that-changes-code-is-read-by-no-code-axis-again.md
under crates/agent-skills/docs/open-issues identifies eleven findings
addressed by that repair.
In the first case the second reading happened only because the session
had lost its original reviewer. These reports establish
the possibility of consequential gaps. They give no failure rate. What the later rounds found, and whether a repair
gets a reader, is in `design@methodology@when-a-repair-needs-another-review`.

A contributor trying to satisfy a reviewer can accept the suggested
repair without establishing the cause or noticing a new policy choice.
The reported observation, its explanation and the proposed remedy can
each be mistaken independently. Reproduce the effect where useful,
distinguish plausible causes and follow the proposed change through
other callers. A failed check or a conflict can present the same
problem. The scope of the change determines what needs examination.

The example in Implementation has two commands that disagree about a file, because a
discrepancy alone cannot establish a defect. A case of ours is behind it. A checkout can
convert line endings without invalidating generated text, while an
explicit write can aim for exact bytes. See
`design@check@generated-text-compared-without-line-endings`.
The method once told that case, with six outcomes. A survey of our examples found it confusing, so the
outcomes are stated without it now.

### Reach the contributor when the activity changes

The catalogue helps someone starting work. A contributor already
responding to a finding may still think of it as review after moving
from prose to a generator. See `design@knowledge@methods-together`.
Teach the transition at entry and point back to the applicable method
when acting on findings. A project can supply specialised methods we
cannot anticipate. Implementation teaches how to examine a repair.
Review judges how much earlier independent scrutiny still applies.

## What can a contributor repair along the way? `subject:incidental-repairs`

### Small discoveries can disappear between tasks

The owner saw agents mention a small defect in passing, judge it too
minor for an issue and leave it unfixed. A future contributor had to
find it again. A false statement left in documentation can do more
harm still. Another session may accept it as a premise for a decision.

Make straightforward corrections when the evidence is readily
available. When the discrepancy merits attention but the right answer
is unclear, preserve the observation without demanding a diagnosis.
An inventory of everything encountered would spend attention even on
discoveries nobody needs to recover.

### What can a reviewer establish from the diff?

The v0.12.0 primer, “Something met outside the task”, used a diff
that explained its own correctness as a test for incidental repairs.
It also excluded any change in behaviour, decisions or test outcomes.
A nearby authoritative source can make a correction just as easy to
check as a self-contained diff. A test can start passing precisely
because the correction restored the established behaviour. Conversely,
one word can change what a project promises while every test stays
green. Keep the question about evidence separate from the question
of authority.

### What belongs in this contribution?

An error that undermines the requested result needs attention even
when it lies in another component. Explicit limits on the assignment
still hold. A separate repair can be well understood yet delay the
work or make its review harder. Weigh those consequences and preserve
a worthwhile discovery for later when handling it now would cost too
much. Use `design@methodology@which-choices-the-owner-takes-part-in` to decide
when a choice needs the owner.

A direction to read a method before editing
code can sound like permission to undertake the edit. So the introduction says what to do
with a problem outside the task under the responsibility to preserve what others will need, which every reader meets
before the list of methods.
A worker's assignment still determines what the worker may change.

## How can one task improve the next? `subject:improvement-opportunities`

### A successful task can hide the cost of repeating it

A contributor moving documentation may work out how to update
citations without altering quoted material. The result can be correct
while the next contributor still has to discover the same traps.
Instructions about maintaining a tool in Implementation miss readers
who can complete the migration entirely as a documentation edit.

Success can also depend on a technique nobody else knows to try.
Waiting for someone to report a problem misses that opportunity.
Ask the main session to identify improvements across activities while
it can still explain what made a difference.

### How far should the contributor take the idea?

Give the main session a way to recognise repeated work, missing
knowledge and useful techniques in the shared introduction. Leave
the comparison of maintenance costs and reuse to Implementation.
A retrospective can explore why a method helped or hindered the work.

The contributor can raise an opportunity without deciding its priority,
building a tool or writing a retrospective. Otherwise a responsibility
to learn from experience can expand every assignment or produce a
report even when the work revealed nothing worth pursuing. A session report is there for an owner who
wants to follow the work, per `design@methodology@session-reports`, and asks for no discovery.
See `design@methodology@incidental-repairs` when a discovery also
calls the current result into question.

### Who would repeat it?

`goal@automate-recurring-tasks` names three kinds of repeated work, and the place for a tool in each case.
A task that users of the project do every week is the easiest to miss. The agent does not feel the repetition, and no session shows it. Design asks what
callers would have to build for themselves, which helps only while an interface is being designed. So the shared introduction asks about users too, where an agent that
only writes documentation meets the question.

An agent proposes a tool that others would be offered. The owner decides what a project offers, and we decide what we ship, per
`design@knowledge-architect@shared-product-scope`. A command for the project's own maintenance commits nobody else.

That a task comes back is not enough. "We won't give a tool for commit that is only a wrapper around git commit", the owner wrote on 25 December 2026. They
want a tool where the logic is complex enough to fail when someone rebuilds it, above all silently, or where rebuilding it wastes effort. It should also be
something that can improve over time. The documentation that brings a tool to its readers is a cost of its own, since agents learn our commands
from it in every session. The goal leaves this out, because it guides each case and promises nothing. The owner sees many more
aspects in applying the goal. `issue@methodology@writing-tools-for-agents` prepares that discussion.

Agents notice such tasks and do not search for them. A duty to look at each change would add work to small ones and invite tools that nobody
needs. The price is that a task nobody's work touches stays unnoticed. Asking users what they do often is the better way to find those.
Converting a project's records to a new version is not such a task, see `principle@compatibility-and-converters-need-a-reason`.

## What can someone rely on while work is incomplete? `subject:unfinished-behaviour`

### A marker can acquire the authority of a decision

The old development skill (v0.12.0, crates/agent-skills/content/skills/development/SKILL.md,
“Incompleteness is recorded, never encoded”) advised recording incompleteness without
encoding it. A refusal introduced to signal work still to come can
look like a deliberate guarantee. Removing it then seems to require
justifying a change of policy, even to someone finishing the work
in the same session. This is a risk identified in the earlier
reasoning. We have no established incident here showing its frequency.

A blanket prohibition would also discourage protecting users from an
answer they could mistake for complete. Ask what the behaviour achieves
today. An intention alone can stay in a plan. An agreed design can state
what is missing, as in `design@knowledge@design-ahead-of-implementation`,
and leave the code free of placeholders. A check that stops a
caller acting on an incomplete inventory serves a present need.

### The same stage tells different observers different things

In a consumer's game engine, an empty stage can establish where a
rule belongs in the execution order. Omitting it leaves that part
of the order untested. An internal trace can already demonstrate
that the engine reached the stage. Reporting an effect to a player
on that evidence alone would be false. The structure can endure
after the missing effects arrive. A test of the order remains useful
where a test requiring the stage to stay empty could obstruct progress.

This example draws on thaum's stubs-over-deferral principle in
docs/principles.md at that project's revision 53656088. A step
whose position is already observable need not emit a second marker
for an internal read. Adding a category to an enumeration can even
change which rules apply. Look for the specific property the new
structure would establish.

### Give the next contributor a reason to reconsider

An adapter can remain necessary across releases while consumers
move independently. The point at which those consumers can switch
matters more than the chosen integration boundary. See
`design@methodology@where-to-divide-work-for-review-and-merging`. Planning explains
consequential transitions to people coordinating the work.
Implementation follows the behaviour to each observer and leaves
a local explanation where an editor could mistake a temporary
restriction for policy. Requiring a separate tracking entry for
every intermediate state would make ordinary unfinished work compete
for attention with the transitions someone actually needs to manage.

## What should a finished branch look like? `subject:one-commit-for-the-records`

On 25 December 2026 a branch of a project that uses these tools added a design subject, corrected it after a review and corrected it again after a
last one, within an hour. The first commit said that the owner had agreed to something, and the third that they had not spoken of it. Each
commit was sound work. Whoever follows the branch reads the wrong statement first.

### The owner reads commits, and agents search them

The owner looks at the difference of the whole branch when rounds of repairs make its commits impossible to follow. They
prefer focused commits that later ones do not touch much again. For documentation they usually want to see the final record at once,
"without going through incorrect texts in the meantime". Agents explore the history of these projects, and each uncorrected
version is one more text they can mistake for valid.

They want a strong preference for commits that build, with room for exceptions. In some projects they favour focused commits
even over that. So Contribute prefers commits that build and lets a clear division come first. A commit that does not build costs whoever
bisects through it, and nobody has measured how often that happens here.

In projects that use knowledge-architect they would still have liked `check` and `commits` to pass on each commit. That gave way when we saw that neither order of
code and records allows it, as shown below.

### Why one commit for all the records?

| Way | What decides |
| --- | --- |
| Fold each repair of a record into the commit it corrects | Someone has to match each repair with its commit, and a later change of the same lines makes the fold conflict. |
| Squash the whole branch | It loses the division of the code, which helps a reader follow independent changes. |
| Undo all commits and commit again by path | We tried it first. It merged a removal and a pure move into one commit, since both touched the same files, and it lost a plan retired on the branch unless someone restored it. |
| **Keep the commits of code and gather those of records** | It takes few decisions and leaves good commits alone. `squash-scattered` checks that the files do not change. |

Contribute describes the shape, the tools that help and what a rewrite can lose. It gives no sequence of commands. The owner asked for that, because we
cannot foresee every situation, and the session can work out the steps. A reviewer tried our own first sequence on three branches, and on two of them it made good commits of code worse.

`git blame` on a line of a design then leads to one large commit, so the design has to hold its reasons. We ask for that anyway.

Code and records are often committed together. On 25 December 2026, 24 of the 51 commits of one project held both. `history split-by-path`
separates them first, per `design@history@splitting-by-path`.

### Neither order keeps every commit sound

On 25 December 2026 we took the nine merges to main of one day in a project that uses 0.14.0, all that held both code and
documents, and split each into a commit of all Markdown files and one of the rest. `commits` passed on all nine as wholes. With
the code first, seven failed at the commit of code, and with the records first eight failed at the commit of records. A comment cited a design that
arrived later, or a design named a file that did not exist yet. So the order does not matter for the checker. We put the records last because they
are finished last.

`commits` therefore judges the files of the newest commit alone, `design@check@only-the-newest-files-are-judged`.

### Why a default that a project can replace

The owner wants no strict requirement, since the shape may not repay much effort, and wants projects to keep rules of their
own. It is therefore a replaceable part of Contribute, `design@methodology@procedure-replacement`, and no reviewer asks for it. We have not
tried yet whether agents do it well, or whether owners then find branches easier to follow.
