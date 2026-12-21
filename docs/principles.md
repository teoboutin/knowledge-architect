# How we make design choices in knowledge-architect

These principles guide choices that recur across the project. Each explains
what to examine and how it can change a decision. A particular case can
justify a departure. Explain which consideration carries more weight and
why. If exceptions recur under similar conditions, examine the scope
and guidance for applying the principle. A single case that undermines
its reasoning can justify reconsidering the principle itself.

The tables name distinctions that help us discuss a choice. Their examples
are illustrative. Several concepts can apply to the same situation.

## Choosing a design

### Judge alternatives on their merits and decide when to change separately `##judge-design-and-timing-separately`

The owner has seen agents favour an existing choice simply because changing
it would reverse a recorded decision. That can keep a better alternative
from ever reaching discussion.

Ask which design would best serve the project's purposes if we were choosing
today. Examine the existing design's reasons, the experience of using it and
the consequences of each alternative under the same conditions. Count any
commitments created by an earlier approval. Prior approval alone adds no
cost to reversal.

Then examine the transition. Identify actual losses, risks, effort and ways
to stage the change. Rewriting a large record can affect the schedule.
That effort alone gives no reason to abandon a better design. Preserve the
opportunity and what would make it worth pursuing.

**Applies to:**

- `*`

### Design for adopting projects and account separately for developing klarch itself `##start-from-adopter-needs`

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

**Applies to:**

- `*`

### Justify compatibility and migration machinery by the problem it solves `##migration-by-hand`

The owner has repeatedly observed agents treating backward compatibility
as a requirement even when the project made no such commitment. When a
break is accepted, the same concern can reappear as an expectation that
we supply an automatic migration for every case.

An adopter pays for a repair when upgrading. We maintain each additional
reader, fallback and conversion path across subsequent changes. Their
interactions can make failures harder to anticipate and diagnose. When
ordinary reads must distinguish successive formats, even projects that
have upgraded can pay in performance and reliability.

#### What do adopters depend on?

Compare the proposal with the last release and any earlier versions
we still support. Check actual deployments and commitments, including
any made before release. A format introduced and replaced on a branch
may never have reached an adopter. Writing upgrade instructions from
the last development change alone could also miss the format adopters
still use.

#### Is compatibility worth maintaining?

Identify what someone would lose and estimate the work of adapting
a real project. Compare that with the recurring cost of supporting
both behaviours. During experimental 0.x releases the owner accepts
breaking changes and gives preserving useful capabilities priority
over avoiding migration. Revisit that ranking as stability approaches.

#### Would an accepted break justify a converter?

Expect an adopting project's agents to handle ordinary repairs. Describe
the changes in the release notes. Where an old form could silently hide
knowledge, misdirect a reference or make exploration unreliable, give
the contributor a finding that locates the problem and explains the
repair. Leave lesser editorial improvements for the next visit.

Our records combine checked structure with prose. A converter can produce
a valid record while losing the very distinction the author meant to
preserve. For example, replacing a link to a particular heading with a
citation to the whole area can pass every reference check. Reporting a
successful migration can then discourage anyone from looking for the loss.

Reserve automation for a substantial gain. Name what the transformation
can preserve and how to verify it. A repetitive file move can justify
comparing subject bodies and incoming references before and after the
move. When preserving the intended destination requires interpreting
the surrounding argument, point the adopting contributor to the original
passage and leave that choice to them. State what remains to be examined.

**Applies to:**

- `*`

### Keep the cost of supporting another environment in view `##consider-portability`

When choosing a dependency or interface, ask which intended users it
would exclude and what would need to change to serve them later. Prefer
a portable alternative when it meets the same needs at comparable cost.
Otherwise isolate the dependency where its guarantees matter. Linux
worker supervision, for example, need not limit where a project can run
its verification gates. Set actual support and release commitments in
design so this preference creates no implicit promise to every platform.

**Applies to:**

- `*`

### Judge a failure under the conditions the design relies on `##judge-failures-in-context`

Describe how the failure arises and what someone stands to lose. Where the
boundary is unstated, start with ordinary intended use, including
interruptions, mistakes and unusual but valid inputs. When a disputed case
reveals an unstated dependency, establish it and explain where it matters.

Check which guarantees apply independently of expected use. For example,
a safe Rust interface must remain sound even when a caller uses it in an
unanticipated way.

For example, owners can leave a question unanswered. Keeping dependent work
pending protects their authority. Trying to make an unwilling owner answer
would add work to every discussion without improving that protection.

When a proposal also serves other conditions, weigh its benefit and cost.
A cheap safeguard can be worth keeping. A useful extension can justify
broadening the conditions we support. An unaddressed hypothetical alone
does not establish a defect.

**Applies to:**

- `*`

### Keep the scope of a decision clear `##scope-of-a-decision`

When an owner proposes a solution, identify what they want to achieve, what
they have chosen and what they expect to be true. Test technical premises.
A preference can settle a choice without proving any factual claim.

When new evidence challenges a decision, name the premise it changes and
trace the consequences. Bring a conflict with a goal or a reserved choice
to the owner. Reconsider delegated decisions on the strength of the reasons
now available. Silence about a proposed interpretation supplies no approval.

**Applies to:**

- `*`

## Preserving knowledge

### Preserve what helps a future contributor decide `##preserve-knowledge-for-future-decisions`

Let contributors build on understanding already established. Checking
whether an explanation still applies can take far less work than deriving
it again. Even a reader who succeeds in reconstructing it may have spent
time that every subsequent reader will have to spend too.

Start with the judgement a future contributor will face. What would
help them recognize a constraint, distinguish alternatives or avoid
repeating an investigation? Consider what they might misunderstand or
undo without that knowledge and what unnecessary constraint they might
infer from the way we express it.

For a fact about the implementation, ask where a reader could verify it
and what would lead them to look there. Sometimes the most useful thing
to preserve is why the fact matters and how to check it.

Once a principle or decision merits a place in the record, preserve what
determined the choice and why, even when it seems unlikely to be challenged.
Try explaining the same choice from a different premise. Would the two
explanations lead readers to different conclusions if circumstances changed?

For example, someone might infer that we keep issues in the repository
because we lack a suitable issue tracker. A new tracker would answer that
concern while leaving us with another service to manage and a need for
offline access. The location of the files alone cannot settle the question.

Bound an investigation by the question that justified it. When it also
establishes something useful for another purpose, weigh the cost of
rediscovering it. A costly finding can deserve preservation before anyone
has planned the change that will use it.

Keep an explanation together where readers need to see how its parts
interact. Split it when those parts are useful or likely to change
independently. Make enduring knowledge recoverable with the version it
describes. Preserve evidence of how a discussion unfolded separately when
it has continuing investigative value.

**Applies to:**

- `*`

### Recover the problem before retiring its solution `##recover-the-problem`

A successful solution can hide the difficulty that made it necessary.
Before replacing an implementation, removing a check or rewriting a
method, ask what would become difficult or go wrong without it. Look for
the original concern in the record, tests, issues or history. Check who
still depends on the result and which conditions have changed.

Examine what the old solution itself made harder and whether it created
problems the replacement would avoid. Compare the alternatives against
the needs that still matter.

Some problems disappear with the old procedure. Others persist but
another mechanism handles them, or the remaining risk is worth accepting.
Where the problem still matters, follow a concrete case through the
replacement. Check that the intended result survives at the point of use.

When replacing part of our methodology, distinguish the procedure
from the responsibilities, reasoning and knowledge of available tools
that it delivered. Follow each surviving need to the reader who has
to act on it. Check when they learn it and whether they can tell what
still binds. Decide explicitly which responsibilities to retire.
A worktree command can be easy to rediscover once someone knows to
look, yet removing the procedure can leave a session unaware that it
shares its checkout with other contributors.

For example, teaching readers how to interpret checked references during
setup can look like a complete transfer of that material. A newcomer
joining an established project may never run setup. Try following a
reference from the first document that newcomer encounters.

**Applies to:**

- `*`

### Preserve uncertainty as knowledge changes hands `##preserve-uncertainty`

Distinguish what someone observed, what a source claims, what we inferred
and what someone chose. Preserve the limits that could change a later
reader's conclusion. If we cannot recover why an implementation took its
present shape, say what we know and leave the reason open.

Even a thoroughly investigated choice can be provisional or a tie.
Record what would resolve the uncertainty or why either option would do.
When summarizing or retrieving a finding, preserve the source, version
and limits that affect its use. An observation about an earlier revision
can prompt a check today without becoming a standing instruction.

A convincing justification devised today can support a new decision.
Attributing it to the original decision would give future readers false
confidence about what was examined then.

**Applies to:**

- `*`

### Structure knowledge where it helps people exercise judgement `##structure-for-judgement`

Look for places where expressing a judgement once lets others build on it.
An author who identifies a dependency can record it explicitly so a tool
can find affected decisions after a change. Future reviewers can then spend
their attention on whether those decisions still hold.

Count the judgements left to contributors and reviewers across the
whole task. Each apparently easy choice competes for attention with
the others. Where a convention makes a mistake impossible or lets a
tool detect it, weigh that saving over every later use. For example,
giving a group an identity when it is written lets someone cite it
later without editing an unrelated document or inventing a workaround.

Ask what the structure lets someone do later. A declaration that the author
examined all dependencies tells a reviewer little about which ones mattered
or what the author missed. Requiring such declarations can draw attention
away from the investigation. Prefer evidence the work already produces.

Keep room for explanations whose useful shape depends on the subject.
For a worker reply, a single marker can tell a coordinator to seek help
while the worker explains the difficulty in its own words. For a plan,
a stable identifier can let readers refer to a decision while its author
chooses how best to explain the reasoning.

**Applies to:**

- `*`

### Give structure and citations a concrete use `##purpose-of-structure-and-citations`

Before requiring a field, classification or relationship, show what a
contributor or tool can do with it. Ask what could be missed if it were
absent and what a mistaken declaration would cause. Check whether a tool
can actually establish the property a reader might infer from its verdict.

For a relationship, start from each end in turn. What does its spelling
tell a reader? What can a contributor discover from here? What needs
reconsidering if either end changes? A spelling that resolves correctly
can still lose a useful route if a reverse lookup overlooks it.

Include the effect on what contributors think to record. Even an empty
register can help someone recognize a kind of knowledge worth preserving
and see where to put it.

Cite a source where it supports a particular inference, helps someone find
needed context or lets a tool follow a meaningful relationship. Test the
link by asking what the reader learns from following it. Preserve useful
relationships when repairing broken references. Remove empty ones.

**Applies to:**

- `*`

### Define simple conventions for the knowledge tools must recognise `##conventions-for-modelled-knowledge`

Knowledge-architect can specify how projects express the distinctions
its model reads. Start with what authors need to express and what a
reader or tool should recover. Choose a familiar spelling that makes
the relationship clear at the point of use.

For example, an inline Markdown link puts a destination beside the
words a reader follows. With reference-style links, the order of
definitions can differ from the reading order. If either spelling lets
authors express the same navigation, we can require the simpler one.
Supporting both costs every tool that has to interpret their meaning
consistently.

Make the declared meaning unambiguous. If a target has a recognised
identity, a convention can make that identity visible to the reader
and recoverable by a tool. A tool can then establish which subject an
author cited. Judging whether that subject supports the argument still
requires reading it.

Make the convention discoverable. Where a plausible alternative would
silently lose a relationship, show the author how to express it in the
accepted form. Reconsider the restriction when it prevents useful
expression or makes ordinary work needlessly difficult. Leave unrelated
presentation choices to the author.

**Applies to:**

- `*`

### Keep independently useful explanations reliable `##reliable-explanations`

A pointer alone can leave a reader guessing how a premise applies.
A handwritten account can stay plausible after the source changes.
Ask what establishes a shared premise. Try replacing one solution,
then correcting the premise. Which conclusions need reconsideration
in each case? Two explanations can draw on the same fact independently.
See `design@knowledge@shared-premises`.

Cite maintained project knowledge where it governs a choice and explain
its consequence in the terms the reader needs. Preserve qualifications
that could change the conclusion. When several readers must apply the
same evolving standard, prefer a common source and check that each
receives the criteria at the point of use.

For example, review guidance can tell a reviewer to copy a reproducer
out before releasing a checkout because the next user can discard it.
A change to the disposal policy would warrant revisiting that advice.
The exact directory layout of the pool could change without affecting
the advice. Repeating it here would create another place to forget.

When changing a claim, inspect incoming references even if the identifier
survives. Check both the repeated premise and the conclusion drawn from
it. Follow likely uses outside the checked references as well.

**Applies to:**

- `*`

## Shaping the methodology

### Use tools for predictable work and agents for judgement `##tools-and-judgement`

Repeating a predictable operation by hand consumes attention and creates
opportunities for omissions. Prescribing each step of an investigation
can prevent an agent from following an unexpected lead.

Break an activity down far enough to distinguish what a tool can establish
from what requires interpretation. Let tools collect changes, identify
references, run checks and make evidence accessible. Give agents the
questions that need exploration, comparison or judgement.

For example, a tool can list every changed decision. A reviewer can judge
whether its rationale still holds and look for a decision the author missed.
Requiring the author to declare that all decisions were considered adds
little evidence either way.

**Applies to:**

- `*`

### Preserve opportunities for judgement in tools and methods `##preserve-opportunities-for-judgement`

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

When a precaution applies rarely, ask which tool first knows enough
to recognise the situation. Can it explain the risk and how to proceed
before the user incurs it? Keep enough guidance earlier for choices
people must make before invoking the tool or when working without it.
A confirmation flag earns its cost only if the pause helps someone
make a consequential choice.

For example, a tool could update every citation after a rename. Show
how to find the passages that relied on the original claim while
the author can still compare them with it. See
`design@knowledge-architect@attention-after-automation`.

**Applies to:**

- `*`

### Distinguish a responsibility from a useful technique `##responsibilities-and-techniques`

A method that worked once can become hard to recognize after successive
exceptions stretch it to cover unrelated work. Before adding an exception,
check which question the instruction directs the agent to answer. Asking
which decisions were made invites an inventory. Asking what a future
contributor would struggle to judge helps identify knowledge worth keeping.

Consider how much of an intervention is needed. Could we offer a capability,
explain a constraint
or recommend a technique? What would justify requiring an outcome or
prescribing the steps to reach it?

Identify the failure a proposed requirement would prevent. Try a different
way of accomplishing the same purpose, including on a smaller task. If the
alternative works, teach when the technique helps and leave room to choose.

| Concept | What the reader needs to know | Example |
| --- | --- | --- |
| Requirement | Which outcome or action is essential, and why? | Seek independent review so another reader can challenge the author's assumptions. |
| Method | When would this approach help? | Test the design by asking what happens if a premise fails. |
| Capability | What can a tool do for me? | Dispatch reviewers against a committed tree. |
| Reference | What knowledge can I draw on? | Consult examples of test architectures. |

A session should consult the relevant method. Make clear which outcomes
matter, which steps are essential in their own right and why. Before making
a technique compulsory, consider the cost and exceptions it introduces for
work unlike the case in which it succeeded.

Demand stronger reasons as recurring cost or restrictions on judgement
increase. Apply this test to requirements imposed by tools too.

**Applies to:**

- `*`

### Give readers a way to reach the result `##actionable-guidance`

Describe an occasion the reader can recognize, a useful action and how to
interpret its result. For example, to judge whether a test distinguishes a
specific failure, introduce that failure and see whether the test detects it.

| Kind of guidance | How to make it actionable |
| --- | --- |
| Mechanical operation | Show how to perform it and interpret the result. |
| Investigation | Identify sources and observations that distinguish competing explanations. |
| Judgement | Explain which considerations matter and when they change the conclusion. |
| Creative design | Give a way to generate alternatives and explore their consequences. |

A single method can do several of these. For example, representing an
external action as data suggests a different architecture. Trying a failed
action then helps test whether recovery is understandable and reliable.

When a choice turns on a distinction, give readers terms they can reuse.
Define them and show a case where the difference changes what to do.
For example, a slot is a reusable checkout and a lease gives one worker
temporary use of it. Releasing a lease allows the next worker to reuse
the checkout and its build cache. Deleting the checkout would defeat
that purpose.

Try the instruction from the intended reader's position. Could an agent in
an adopting project recognize the occasion without our private context?
Can a project owner find out what the agent was told? If the answer depends
on a fact the reader lacks, supply the fact or a way to obtain it.

**Applies to:**

- `*`

### Account for the recurring cost of our tools and workflow `##lifetime-cost-of-work`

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

**Applies to:**

- `*`

### Economize knowledge and delivery before shortening expression `##economy-of-delivery`

| Form of economy | Question | Example |
| --- | --- | --- |
| Economy of knowledge | What would a future reader lose if we omitted it? | Preserve an easily checked environmental limit that a reader would never think to check. |
| Economy of delivery | Who needs it, and at what point can they use it? | Give a designer the relevant constraint and offer the full investigation on demand. |
| Economy of expression | After shortening, can readers still tell which action follows under each condition? | Keep a list when a single sentence would blur independent conditions. |

Consider all three in that order. When valuable knowledge grows, examine
what a reader has to find, load and piece together for one real question.
Improve organisation and selection where unrelated material obscures the
answer. Remove obsolete or misleading accounts and weigh the effort of
keeping volatile information true.

Test discovery as well as retrieval.
A reference available on request helps only if the reader has reason to
look for it. A longer explanation delivered selectively can cost less and
teach more than compressed instructions delivered on every occasion.

**Applies to:**

- `*`

### Trace where relevant knowledge was lost `##trace-knowledge-loss`

When a contributor overlooks a constraint, follow it from its source
to the decision. Try this for both project knowledge and the methods
we teach. Establish where the evidence runs out before choosing a repair.

| Possible gap | What to investigate |
| --- | --- |
| Recording | Where could someone have learnt the constraint at the time? Did anyone write it down? |
| Representation | Could the model recognise the passage as the kind of knowledge the reader sought? |
| Discovery | Would the search or handbook pointer lead someone who knew only the problem to that passage? |
| Delivery | What reached this contributor before the choice? Compare the actual brief or exchange with the available material. |
| Interpretation | What did the reader understand the passage to mean in this situation? |
| Application | If the reader understood it, what competing demands or practical obstacles affected their choice? Was departing from it justified? |

When designing a selection tool, identify what it cannot see. Give
readers a route beyond its results. An author and an independent
reviewer starting from the same selection can share the same omission.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `model`
- `check`
- `query`
- `orchestration`

### Match the evidence to the claim about a method `##evidence-for-methods`

A reasoned argument can justify offering a new method. Explain what it
should improve, how and under which conditions. Keep the expected benefit
distinct from an observed result. Consider the evidence more carefully
as the cost of requiring the method increases.

| Claim | Useful evidence | Limit |
| --- | --- | --- |
| Harness behaviour | Probe a mechanism under controlled conditions. | Other configurations or versions can differ. |
| Instruction following | Observe whether the agent takes the specified action. | One response establishes neither reliability nor quality. |
| Engineering quality | Examine the consequences in real project work. | Other differences between projects can explain the result. |

A contrived assignment can make its own peculiarities determine what
looks like a success. Distinguish improvements in the resulting project
from improvements in how faithfully an agent follows a procedure.

**Applies to:**

- `knowledge-architect`
- `methodology`
- `testing`
- `agents`
- `orchestration`
- `harnesses`

## Engineering and verification

### Give each test ownership of its scratch directories `##test-scratch-lifetime`

Leftover test directories once exhausted the temporary filesystem's
inodes and blocked unrelated builds. Cleanup at the end of a test
misses the runs that unwind through a failed assertion.

Keep a `tempfile::TempDir` in the test or fixture until the last use,
including for scratch space under `CARGO_TARGET_TMPDIR`. A static guard
never drops. Arrange for handles into the directory to close before
the guard drops.

Use a `klarch-` prefix so we can recognise leftovers if the process
is killed or removal fails. A familiar prefix alone does not establish
that an abandoned directory is safe to remove.

**Applies to:**

- `*`

### Verify important claims before relying on them `##verify-claims-before-reliance`

Identify what could establish the claim and check the relevant version,
conditions and scope. Inspect a primary source, follow a caller or run a
trial that distinguishes the competing explanations. Match the effort to
the consequence of being wrong.

Before repeating an investigation, identify what remains to be established.

| Purpose | Question | Useful approach |
| --- | --- | --- |
| Establish a fact | What evidence distinguishes the possible answers? | Inspect the relevant source or run a discriminating trial. |
| Check continued applicability | Does the earlier result still cover this case? | Compare the inputs, assumptions and versions that could change the result. |
| Obtain independent scrutiny | What could the first investigator have missed? | Form an independent view from the evidence before comparing conclusions. |

A small applicability check can save a costly investigation. Independent
scrutiny can justify repeating the investigation even when nothing changed.

Apply this to an owner's technical premise, an agent's finding and our own
record. A reviewer can identify a genuine defect while proposing a repair
that would break a more important use.

**Applies to:**

- `*`

### Make the limits of an answer visible to its caller `##incomplete-verification`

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

**Applies to:**

- `*`

### Judge the work against the criteria that apply to it `##distinguish-review-findings`

Start with an independent examination of the resulting project. Consult
evidence of the process where it helps test a claim or the action itself
matters, as with owner participation in design. Making evidence available
creates no general obligation to audit every item.

For a review finding, identify the affected use and the evidence of a
failure. Distinguish a required correction, a challenge to the governing
criterion and an opportunity to improve the work. A reviewer can raise
all three without giving them the same authority.

Examine both what the supplied knowledge requires and what it might have
missed. Give the reviewer room to choose sources and experiments. Repeating
a routine gate is useful when there is a specific reason to doubt its result.

**Applies to:**

- `*`

### Protect project work when a tool changes state `##protect-project-work`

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
the uncertainty. Respect decisions reserved to the owner.

A verified slot can be reset after release. Its holder agreed to give
up the checkout contents. That agreement says nothing about a similar
directory of unknown origin or a report kept separately for the caller.

**Applies to:**

- `*`

### Separate execution permissions from decision authority `##permissions-and-authority`

Ask two questions. Can the process perform the operation in the environment
the adopter provides? Who can decide whether it should happen? Permission
to run a command settles only the first.

Leave isolation policy to adopters. Account for the processes and resources
our tools control. A worker that outlives its lease can interfere with
another worker even on a machine where both are fully trusted.

**Applies to:**

- `*`

### Derive project-specific answers from declared inputs `##declared-project-inputs`

Identify which facts vary between adopting projects. Trace each
to a declaration, an observation of the project or a documented
default. Try an adopter whose layout or command differs from ours.
Does the answer follow that project's inputs?

For generated material, identify the inputs needed to reproduce it.
A contributor using a different checkout should be able to tell why
their result differs. Check for incidental dependencies on the working
directory, local configuration or files outside the selected revision.

**Applies to:**

- `*`

### Give each answer one authoritative computation `##one-computation-per-answer`

When two operations appear to answer the same question, compare
their inputs, scope and the meaning of the answer. Where these agree,
share the logic that determines it. Independent implementations can
drift each time one gains support for another case.

Where the questions differ, identify the facts both callers need.
A checker and an exploration tool should agree on which declarations
they found in the same tree. A missing identity can warrant a finding
while the exploration tool still shows the passage for repair.

Try changing one input that both use. Would each caller see the
change? Follow the result through selection and presentation. A
correctly resolved citation can still disappear from a reverse lookup.

**Applies to:**

- `*`

### Exercise the behaviour a consumer can observe `##test-observable-behaviour`

Choose an integration test that uses the interface a real consumer has and
exposes a failure that matters to them. Test internal distinctions directly
where the public result cannot reveal them. Before expanding an interface
for a test, identify who else needs that information and why.

**Applies to:**

- `*`
