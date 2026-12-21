# Preserve knowledge as it emerges

## Essential responsibilities

%% See `design@methodology@recognise-valuable-knowledge`.
- **Preserve what future contributors will need.** As you work, look
  for problems, constraints and reasoning someone could miss or have
  to establish again. Keep the explanation where a reader facing that
  question can find it.
%% See `design@methodology@grounds-for-a-choice`.
- **Represent what you know faithfully.** Distinguish observations
  from inferences and state the limits of each claim. Preserve the
  reasons that actually informed a choice. If you cannot establish
  them, say what remains uncertain.
- **Keep the current account accurate.** Separate intended changes from
  what the project does today. When the record and the implementation
  disagree, investigate which needs correction. Make unresolved
  discrepancies visible.
%% See `design@methodology@maintaining-affected-knowledge`.
- **Check what depends on an edit.** Before changing or removing an
  account, identify what readers and implementations rely on it for.
  Revisit affected conclusions and repair misleading uses, even when
  every citation still resolves. A tool that updates links can leave
  the arguments around them unchanged.

## What will another contributor need?

Imagine the next person changing this part of the project. What
could they break or have to rediscover if they had only the result?
Would they even suspect that they needed to check? Use
[investigation](handbook:methods/investigate.md) to distinguish what
you noticed from what you established. Use [design](handbook:methods/design.md)
to explore what would still matter if the solution changed.

| Purpose | Where to put it |
| --- | --- |
| Develop an explanation or coordinate a trial | A [working document](handbook:methods/plan.md) can hold guesses, open questions and corrections. Mark what is settled before someone acts on it. |
| Guide future work | Maintain the explanation with the project. State the grounds and qualifications a reader needs today. |
| Recover how the choice arose | Preserve useful historical material with enough context to interpret it. |

One finding can serve several purposes. A reproducible observation can
go straight into the maintained record even if there is no plan.
A session's local journal can help recover the details while you work.
Check the original observation and its context before relying on a note.

For a tentative lead try
`{{command}} journal note 'Check the timeout premise' --source 'experiment at revision …'`.
A source can point to a saved artifact. Save the artifact separately.
A note needs no disposition. Keep standing instructions and contracts in
the maintained project. Autonomous harness memory can keep directing
work toward an API long after it disappeared.

## Choose a home for the knowledge

When moving an explanation into the record, keep its attribution
and uncertainty intact. If the owner reported a failure and you
suspect a cause, distinguish their account from your explanation.
If the original reason for a choice is unknown, say so. Explain
separately any grounds for keeping it today.

Ask what kind of claim the reader will encounter.
A goal binds because the owner requires it. A principle offers transferable reasoning. An assumption
states a condition we rely on. Grounding tells us what was observed,
reported or inferred. A design explains a subject and the choices behind
it. See [foundations](handbook:references/foundations.md) for how to
challenge each and when to seek an owner ruling.

You know where to look because you just did the work. Even a reader
who can reliably reconstruct the explanation may benefit from being
spared the effort. Ask what the existing material already explains
and what would lead a newcomer to it.

A test may explain the behaviour it protects while leaving the reason obscure.
A short explanation beside it may be enough. If the reason itself answers
a question callers will need to revisit, give them an account they can
find and challenge. Consider where an explanation might drift, hide something
important or make an incidental choice look binding.

| What you encounter | Possible response |
| --- | --- |
| A settled principle or assumption already guides work | Explain its basis, scope, application and limits now. |
| A record conflicts with reality | Expose the discrepancy in an issue while establishing which side needs correction. |
| A decision awaits implementation | Keep intended behaviour in the plan. Prepare records alongside code on the branch and check what is true before integration. |
| An investigation establishes more than you needed | Preserve costly reusable findings with their sources and conditions. |
| An implementation detail matters only at its use | Explain a surprising mechanism locally or a caller obligation in API documentation. |

These are examples. A routine search command might add little. Unusual
flags needed to reproduce a measurement can be essential.

%% See `design@knowledge@design-subjects` and `design@methodology@explaining-design`.
%% See `design@methodology@reuse-investigations`.
### Would readers use this knowledge as a collection of its own?

%% See `design@knowledge@project-map` for how readers discover local collections.
Imagine replacing the implementation. What would people still read,
discuss and maintain together? Who would come for that account even
if they never worked on the software?

| Collection | What its readers share | What to keep distinct |
| --- | --- | --- |
| Numerical methods | A scientist choosing a method and a developer implementing it can use the same equations, assumptions and limits. | Explain a practical approximation in the solver design. Keep the conditions and results of a convergence study in grounding. |
| Game design | Writers, artists and developers can describe the game's identity, systems, visual direction and intended player experience while implementation catches up. | Distinguish the experience you want from observations during playtesting and from what players can do in the current release. |

A concern shared by several components can still be an engineering
problem that belongs in a parent's design area. Try explaining the
purpose to a reader. If they would expect a reference work with its
own topics and audience, consider a custom subject register. Cite it
where it informs the implementation so that readers can find the
shared explanation without having to reconcile two versions.

Use the same arrangement of maps, area files and subjects as for
grounding. Choose where to keep the collection and
[help newcomers discover it](handbook:references/handbook.md)
before they know its name.

## Preserve an investigation someone else can build on

Someone may need a finding long after the proposal that prompted
the investigation has been dropped. Give it a grounding account a
reader can find independently when that would save significant work
or help them recognise a consequential fact. A short observation
needed to understand one argument can stay with that argument.

Try explaining the finding to someone about to use it on different
inputs or extend it to a new case. Use these questions to find what
they would have to guess.

| Concept | Question for the writer |
| --- | --- |
| Question | What were you trying to establish? |
| Source | Where did the information come from? Which passage, revision or witness could a reader consult? |
| Circumstances | Under what conditions did you obtain it? |
| Method | How did you examine the source or produce the observation? |
| Observation | What did you find? |
| Interpretation | What does the evidence suggest and why? |
| Limitations | Which cases or competing explanations remain open? |
| Reproduction | How could someone obtain comparable evidence? |
| Applicability | Which differences could change the answer for another use? |

Choose headings that help readers find their way through the account.
Several questions may take only one sentence to answer.

**Reading a specification.** Identify the edition, passage and relevant
exceptions. Distinguish the stated requirement from your interpretation
of how it applies to a particular input. If you read a summary, give
the source you actually consulted.

**Reporting an observation.** Suppose an operator says imports sometimes
stall after a restart. Preserve which runs they remember and how they
recognised the stall. If you suspect a stale lock, say what suggests it
and what evidence would distinguish it from a slow recovery. A reader
can use the report while the cause remains open.

**Extending a measurement.** Keep the workload, method and result
together. If the next version uses a different reader, the original
timing still describes the earlier run. Explain which comparison would
make a claim about the new reader meaningful. If you discover that
the timer omitted part of the original operation, correct the account
and revisit conclusions that depended on the measurement.

### Give a finding an address

%% See `design@knowledge@grounding-subjects`.
Choose the component whose contributors will need the evidence.
Look in its docs/grounding/README.md or run
`{{command}} show register@<component>@grounding` with its anchor.
If the directory is absent, create it with a README.md.

Suppose the component studies measurements. To add an area in
instruments.md, put a bullet like this in the README after its
level-one title and any shared introduction. Substitute the anchor.

```markdown
- `grounding-area@<component>@instruments` covers sampling and calibration.
```

Give instruments.md its own title, then introduce the findings.
For example, here is a hypothetical trial.

```markdown
# Instruments

We captured the live CSV export from a Model L logger running
firmware 2.4 at one sample per second during a bench test.

## How the logger represents a missed sample `subject:missing-samples`

### Disconnecting the probe

We disconnected the probe for one sampling interval. The logger
wrote the time with an empty value field. On reconnection the next
row held a number.

### Only the live export was tested `tag:applicability`

We have yet to check what the archive export does with the gap.
```

Give each subject a unique identifier within the component's grounding
register, using at least two hyphenated words. Include at least one
internal heading. The optional applicability tag draws attention to a
condition someone reusing the finding should examine.

To subdivide an area, replace its file with a directory of the same
name and a README.md listing its children in reading order. Start
each bullet with the complete area citation, for example
`grounding-area@<component>@instruments/loggers`. Put shared context
before any navigation bullet or second heading so readers inherit it.
Keep supporting files under material/ alongside the map. A path
citation can lead readers to a raw capture without treating it as
part of the checked prose.

Try `{{command}} show grounding@<component>@missing-samples`.
Would someone opening that subject alone know the limits of the
observation? Add any missing qualifications there.

%% See `design@knowledge@direct-reliance`.
If a finding depends on another finding, say which one. Suppose you
compare two stations by counting missing samples. The comparison
depends on how the logger represents a gap. In the comparison subject
you can write a bullet at the left margin, substituting the component
anchor in the citation.

```markdown
- `relies-on` `grounding@<component>@missing-samples`
  We counted empty fields as missed samples in both live exports.
```

Keep the marker and citation alone on the first line. An optional
explanation continues on lines indented by two spaces until a blank
or unindented line. If you have several reasons for relying on the
same finding, explain them together.

Open the comparison with `{{command}} show`. It should bring the
live-export qualification to your attention. Readers see the titles
of applicability sections of direct grounding premises. Open the
evidence itself to judge the limits. An ordinary citation can point
to a useful comparison without declaring such a dependency.

When splitting a survey, follow a citation to each new account.
If it says “the same version”, can you see which one? Check the
passages that used to cite the survey too. A paragraph might draw
on several findings even if it named the file only once.

## Explain an engineering problem and its resolution

A **design subject** is an explanation a reader can find and cite
as a whole. Someone encountering a difficulty may have no idea which
solution to look for. Help them recognise the subject from its title
and opening.

Aim for a reader who can explain the problem or opportunity, how
the solution addresses it, why it fits and what could change that
judgement. Leave genuine gaps in the evidence visible.

### What would help a reader understand the design?

Try explaining the design to someone about to change it. Where would
they have to guess? Use whichever questions help fill those gaps.

| Concept | Question it answers |
| --- | --- |
| Engineering problem | What difficulty, need or opportunity calls for a solution? |
| Context | Under which circumstances does it matter, and to whom? |
| Manifestation | How might someone encounter or recognise it? |
| Mechanism | What explains how it arises? |
| Consequences | Why does it matter enough to address? |
| Resolution | How does the design address it? |
| Reasoning | Why favour this response over others? Which costs or compromises did we accept? |
| Limits | What remains unresolved or uncertain? Which conditions could change the answer? |

A symptom can have several causes. Follow the mechanisms far enough
to explain the choices a reader might question. Distinguish what you
observed from what you suspect. A useful explanation can leave the
root cause open.

### Where should the explanation begin?

Choose an opening that gives the reader a reason to follow the rest.
The questions above supply material. They prescribe neither fields
nor a reading order.

| Starting point | When it helps | Possible opening |
| --- | --- | --- |
| Concrete failure | The difficulty is surprising. | Retrying a failed checkout can hide the original error. |
| Desired capability | Readers need to imagine a new use. | An experimenter wants to compare two runs on one time axis. |
| Conflict | Two desirable properties compete. | Keeping failed imports helps diagnosis but can expose incomplete results to readers. |
| Distinction | Similar cases call for different treatment. | A checkout that nobody has used and a checkout someone has released can both look idle. |
| Common question | Several choices make sense together. | Which tree should a pre-commit check examine? |
| Principle or observation | The reasoning transfers to several situations. | A successful build tells us little about which inputs it used unless we can identify them. |

Each subject needs at least one internal heading at level four to
six. Choose the wording and order to suit the explanation.

Read the title and internal headings alone. Can a reader anticipate
the answer well enough to choose what to read? If a title suggests
a broader promise than the text supports, narrow it. “Failure can
follow registration” gives more of a lead than “Cause”. A simple
“Limits” can work well when the title already tells the reader whose
limits to expect.

### A failure that survives a change of solution

Consider a pool of Git worktrees. Each worker borrows a checkout
called a slot and releases it after use. The headings in this excerpt
follow the questions a maintainer might ask after seeing a retry fail.

> **What can we discard after a checkout fails?**
>
> Retrying a failed checkout can report that the directory already
> exists. That message hides the first error. Handing the directory
> to another worker risks giving them an incomplete checkout.
>
> **Failure can follow registration**
>
> Git can register a worktree before its checkout hook fails. After
> a failed add, check what the operation left behind before retrying.
> Preserve the first diagnostic even if cleanup also fails.
>
> **A new checkout has never been relinquished**
>
> A worker releasing a slot gives us permission to discard its edits.
> No such release covers changes a failing hook made during creation.
> Some index flags can hide edits from Git's usual checks. We look
> for those flags and check that HEAD still points directly to the
> requested commit before asking Git for ordinary removal. We accept
> that a failed checkout may occupy space and need investigation.
> If removal is unsafe or fails, we report where the checkout remains.

Try replacing the cleanup policy. Even a team that keeps every failed
checkout for inspection must still distinguish it from a usable one.
That is a reason to keep the explanation of partial failure when
rewriting the account of cleanup.

### Several choices that answer one question

Put apparently inconsistent choices beside each other. Look for an
example that would break a simpler rule. This excerpt draws on
knowledge-architect's own Git commands. It brings two explanations
together for teaching. Repository selection also matters to people
who have no interest in commit hooks, so it can deserve its own
address in the record.

> **Which tree should a pre-commit check examine?**
>
> A developer can fix a defect in the working tree and commit only
> part of the fix. The check needs to judge what will be committed.
>
> **Even the usual index can describe the wrong tree**
>
> In a trial with Git 2.53.0, a file named `tracked` had an unstaged edit.
> During `git commit -a`, the pre-commit hook read the file with
> `git show :tracked`. It saw the edit through the index named by
> `GIT_INDEX_FILE`. Running the same command with that variable
> removed showed the previous content. The commit included the edit.
>
> **Which settings should follow the caller?**
>
> Our checker discovers the repository from the project directory.
> It clears inherited settings such as `GIT_DIR` that could redirect
> the check to another repository. Clearing the hook's index variable
> too would defeat the check in the trial above. We keep it.
> A separate operation that resets a worktree refuses an explicit
> index because that operation needs the worktree's own index.

The trial explains why the index matters once we support hooks. A
reader weighing whether to keep hook support needs a further argument.
Here a commit message reports that the owner required the checker
to work from a pre-commit hook. Preserve the scope of that ruling.
If the reason matters to a change, ask why checking the resulting
commit later would be inadequate. A missing explanation alone gives
no authority to drop the capability.

### An opportunity to do something new

For a new capability, try walking through an ordinary use. Give the
reader a case that distinguishes two plausible interpretations of
success.

Here is a hypothetical subject in a design area. Its level-three
title ends with a stable identifier. The internal heading explains
how the display and the stored data relate.

```markdown
### Compare runs from the moment a load is applied `##compare-loading-runs`

An experimenter wants to compare how quickly two samples respond
to a load. Recording can begin several seconds before loading, and
that delay varies between runs. Aligning the first readings would
make identical responses appear to start at different times.

#### Align the display on the load and keep the original timestamps

The comparison view takes the recorded load event in each run as
time zero. We calculate offsets for display so an investigator can
still match the original timestamps to an instrument log. A run
without a load marker remains available on its own clock. We leave
it out of the comparison and say which marker is missing.
```

The reason for keeping the clock gives a future designer room to
change how offsets are stored while preserving the link to the log.

### What should survive a replacement?

Imagine removing the solution. What would return? What would an
alternative still have to accomplish? Which difficulties would leave
with the old approach?

Ask separately what you learned while solving them. A report form
that allowed invalid combinations may be gone. Preserve useful
observations as grounding. Identify the version and conditions so
readers can tell which mistakes the old form allowed.

If the reasoning would guide other choices, try applying it in a
second situation before proposing a principle. Keep the lesson where
someone facing that question will look. Retire instructions that only
served the old form.

When rewriting an account, compare the two explanations. Could a
reader now dismiss an alternative for a different reason, overlook
a cost or assume a stronger commitment? Restore missing qualifications
and distinguish a deliberate change of judgement from a change of wording.

## Organise subjects for readers

A **register** collects records of one kind. A component's design
register is a directory. Its README is the **design map**. Each
**area** is a document in that directory.

| Within an area file | What belongs there |
| --- | --- |
| Level one | Area title and any introduction before the first group or subject |
| Level two, optional | Group title and any introduction for the subjects in that group |
| Level three | A design subject with a stable identifier |
| Level four | A landmark within that explanation |

A subject can cover several choices with different grounds. Explain
how the parts fit, which properties matter to preserve and why.
Describing today's mechanism creates no promise to keep it.

%% See `design@methodology@partition-by-argument` and `design@query@register-partitions`.
Use the design README opening before navigation to explain the scope
of the register and how to interpret it. End the opening with a level-two
heading or start the navigation list directly. Begin exactly one bullet
per area with its citation in reading order. To mention an area elsewhere
in a bullet, put the words introducing it first.

### What will the reader already know?

Use an area or group introduction to help someone interpret the
collection. What question brings these subjects together? Which terms
or conditions would a newcomer need throughout? For example, introduce
the difference between preserving a file tree and preserving the history
that produced it before discussing operations that promise one or both.

Try entering halfway through the collection. Give `{{command}} show`
a subject citation. It includes the area and group introductions and
a pointer to the design map. To divide a register among readers,
`{{command}} partition design --bodies` includes the register opening
too. Keep essential qualifications within reach on either route.

If the reasoning behind an introductory statement answers a question
readers would pursue independently, consider giving it its own subject.
The introduction can still explain the conclusion readers need and
point to the argument.

### Where should one subject end?

Examine each consequential choice on its own merits. Then consider
how someone else will use what you learnt. Several choices you debated
separately may answer one question for that reader.

| Concept | How to recognise it | How it helps organise the record |
| --- | --- | --- |
| Complete explanation | Readers can understand and question the answer, including what might change it. | Keep decisive qualifications with the answer. |
| Independently useful explanation | Someone might reasonably come looking for this answer on its own. | Give that question a subject readers can find and cite. |
| Shared context | A convention or distinction helps readers interpret the collection throughout. | An area or group introduction can supply it to each reader. |
| Landmark | Readers of one explanation may want to find a particular part quickly. | Give that part a descriptive internal heading. |

Try writing a sentence that sends a contributor to the proposed
subject. Read what they would receive, including the surrounding
introductions. What can they now decide? What could they get wrong
if they never open the neighbouring subjects?

> Before changing how we enumerate Git references, read what keeps
> a commit reachable after we delete its backup.

A detached worktree's HEAD can keep a commit reachable even when
no branch does. But what if Git can prune the worktree record? And
could two backups justify deleting each other in the same cleanup?
Examine each case carefully. Give them landmarks within the explanation
of what survives cleanup so the reader can judge the whole rule.

Try the reverse too. If you keep everything together, how much will
a reader have to skim to find the reasoning they need?

> Before changing the search display, read which introductions a
> reader needs when opening a result.

An author of the search display and someone checking whether group
names are unique both care about navigation. Each can use a different
answer independently. Give them more precise destinations than a
single subject called “Navigation”.

Existing citations can show you what brought readers to the same
subject. For new knowledge, imagine situations where someone would
use it. Consider what a future editor might miss. If changing a rule
always requires finding its exceptions elsewhere, try keeping them
together. If the parts change separately, try naming the question
each change answers. Several arrangements may serve those readers well.

### When explanations share a premise

%% See `design@knowledge@shared-premises` and `design@methodology@partition-by-argument`.
Explain the premise in the terms that make each argument clear.
Keep the qualifications that could change the conclusion. To decide
what to connect, ask what establishes the premise.

Imagine a tool that saves backups when rewriting Git history. Relying
on reflog entries alone could leave users without a way to recover old
commits once those entries expire. A separate cleanup tool discounts
reflog entries when deciding which backups are safe to delete. Try
two changes.

| Imagine this change | Example |
| --- | --- |
| Replace one solution. Which other explanations need revisiting? | If the rewrite tool switches to another recovery mechanism, the cleanup tool still needs to judge whether it can discard existing backups. |
| Correct the shared premise. Who might now be drawing the wrong conclusion? | If we misunderstood when entries expire, check both the recovery and cleanup arguments under the conditions each assumes. |

Both explanations can mention expiry. Neither needs to cite the other
just because it mentions the same fact. If cleanup also promises to
honour the rewrite tool's recovery policy, point to that policy and
explain which guarantee constrains deletion.

Consider what the next contributor will need to know about expiry
itself. If establishing the behaviour took a difficult investigation,
preserve the evidence with its limits and point to it from the uses.
Even one use can justify saving that work.

An easy lookup can still have serious consequences. Imagine correcting
the fact. How would you find the other uses? If overlooking one could
lose data, consider preserving a short account of the conditions and
linking to it from each use. When correcting it, also search for the
operations affected. A writer might have mentioned recovery without
ever using the word “expiry”.

### When several readers need the same rule

Cite the policy that governs the choice and explain its local effect.
Suppose the project lets each new occupant discard the contents of
a review checkout. That explains why the reviewer must save a
reproducer elsewhere before releasing the checkout. A change to the
disposal policy could affect that advice. Including the exact directory
layout could leave stale instructions after an unrelated move.

When several readers must apply the same evolving standard, prefer
one maintained text. Link to it or derive the presentations from it
when that gives each reader what they need.
For instance, an author and a reviewer need the same criteria for
reporting a measurement. A shared passage can deliver those criteria
to both while each receives different advice on applying them.
For instruction delivery, see [authoring](handbook:methods/author.md).

### Which area and component should hold this explanation?

%% See `design@methodology@recognising-design-areas`.
Imagine someone revisiting the problem without knowing which code
implements the solution. What would they look for? Compare the nearby
subjects. If those readers need a distinct starting point for several
related questions, introduce a design area in its own document
and describe its purpose in the design map. A group can give readers
a landmark within an existing area.

Choose the register by asking who remains responsible for the problem
if the implementation moves. A concern specific to one component can
live there. A shared concern may belong with a common parent or the
project as a whole. For example, keep a project's interpretation of
measurement uncertainty together. Explain the consequence for rounding
beside the display design and point back to the interpretation.

### Keep the reasoning with the choice

Explain an attractive alternative likely to come up again alongside
the choice it helps explain. Make its status clear to someone arriving
through search. If several choices draw on that comparison, point
to where it is argued and explain its consequence for each. Give the
comparison its own subject when it answers an independently useful
question.

A deliberate absence can deserve its own subject. If a silent
failure would undermine an important premise, explain the observation
that should prompt reconsideration there. Build a check or open an issue
if specific follow-up is worthwhile.

## Connect and maintain the account

%% See `design@knowledge@citation-purpose` and `design@methodology@code-change-reads-its-record`.
### What would disappear with this citation?

Imagine approaching the work from either end. At the passage you are
writing, what would someone struggle to find without the pointer?
At the destination, who would benefit from finding this particular
use among the incoming references?

| Purpose | Question a reader might bring |
| --- | --- |
| Justification | Which promise rules out the simpler solution? |
| Explanation | Why does this operation handle an apparently ordinary input separately? |
| Discovery | Where else has this problem arisen? |
| Application | Which implementation and tests put this rule into practice? |
| Maintenance | If we close this issue, which workarounds deserve another look? |
| Scrutiny | Where can I examine the evidence and its limits? |

One useful direction can be enough. These questions overlap. Use them
to judge a connection without having to classify it.

For example, a test may be clear to anyone reading it. A citation in
its comment can still help someone revising a guarantee find the test
that would expose its loss. Conversely, someone learning a technique
can benefit from a link to a worked example even when replacing that
example would leave the technique intact.

Put a citation beside a consequential application. Someone starting
at the rule can then find that use with `{{command}} show`. A design
can illustrate its reasoning with a particular implementation. Avoid
maintaining a second inventory of callers in the design. It can look
complete long after a new caller arrives elsewhere.

Cite the particular explanation, constraint or evidence. If an owner
chose an unusual tradeoff, a general goal about owner participation
rarely explains it. Keep the local reasoning a reader needs even
when they can follow the link.

### How do I write and check a citation?

Use `{{command}} anchors` to find the component name used in citations.
For example, if its anchor is `parser`, try
`{{command}} show register@parser@design` for the inventory of design
subjects or `{{command}} show register@parser@issue` for issues.

Copy the whole citation, including its kind and anchor. Enclose it
in backticks in Markdown or a Rust comment. Replace the placeholders
below with the actual names from the inventory.

```markdown
Keep missing readings distinct from malformed input because the two
counts answer different questions. See `design@<component>@<id>`.
```

A workaround can point to `issue@<component>@<id>` in the same way.
Removing the issue leaves a dangling citation that `{{command}} check`
can report. Revisit the workaround before removing the pointer.

The built-in scan covers `.md` and `.rs` files subject to exclusions.
A citation in a shell script can help its reader, but removing the
target gives no such warning there.

For examples near code or instructions, see
[implementation](handbook:methods/implement.md) and
[authoring](handbook:methods/author.md). If a change depends on
reverse lookup finding a particular use, look up the target with
`{{command}} show` and check for the source location.

### What does the connection mean?

Where a design, principle or assumption depends directly on another
such entry, ask whether losing that premise would require reconsideration.
An optional final declaration can express this connection by itself.

```markdown
**Relies on:**

- `assumption@<id>`
- `design@<component>@<id>`
```

Explain an unclear connection in prose. If A relies on B and B on C,
declare A's reliance on C when it also matters independently. Silence
leaves the question open.

%% See `design@methodology@maintaining-affected-knowledge`.
### What depends on the passage you are editing?

Compare what a reader could conclude before and after the edit. A
spelling correction may leave every conclusion intact. Replacing
“the exporter always includes a timestamp” with “the exporter can
include a timestamp” changes what an importer may assume. Look for
the code that reads the field and the explanation of why it is safe
to require it. A citation to the exporter can still lead to the
right place while the importer now relies on a promise nobody makes.

Use `{{command}} show` with the old citation while it still resolves.
Inspect incoming references and ask which passages draw a conclusion
from what changed. A comparison may still be useful, a workaround may
need a different explanation, and a test may now protect the wrong
behaviour. Search for the literal identifier in files outside the
scan. Search by concept too. Tests and other callers can rely on a
premise without citing it.

Keep a slug through a reversal while it still identifies the subject.
Reconsider it if the scope changes or it now implies a false answer.
At completion compare the proposal with what you learned and actually built.
On a change of meaning check the conclusions readers still draw, even
when identifiers survive. Redirect links by purpose after a split or
merger. Look into history before losing a surprising constraint. Remove
obsolete material and expose remaining discrepancies. Run
`{{command}} check` for mechanical problems. A resolving link can still
support a mistaken inference.

## Track unfinished work

Use the responsible component's open issues directory. Give the file a
stable slug, a kind in frontmatter, a useful title and enough introductory
prose to judge relevance before any further heading.

```markdown
---
kind: observation
---
# Different file counts for the same commit

Two machines reported success with different counts. We have yet to
establish whether Git supplied the same files to both walks.
```

| Kind | Why open it? |
| --- | --- |
| Defect | A known problem needs correction. Give expected and observed behaviour. |
| Observation | A finding may matter but its interpretation is uncertain. |
| Question | An answer would inform a decision. |
| Opportunity | An improvement looks promising without a commitment to pursue it. |
| Task | Intent is established and work remains. |

File an incidental observation with what you know. It can wait for
investigation. A **lead** is a promising direction to examine. A lead
in an issue, a plan example or a reviewer's suggested fix gains no
authority from appearing there. Distinguish it from the
observation, a possible explanation and the desired outcome. Preserve
ideas along the way, optionally under Leads. Say what would distinguish
explanations and what affects timing. Put detailed measurements or
reproduction notes in an optional final level-two Supplement. Keep
essential qualifications in the introduction or main account.

If a finding calls a design or promise into question, cite it in
the issue. For instance, an importer might count a field containing
only spaces as corrupt. Point to the rule for missing readings and
say whether it covers whitespace or leaves that case open. Someone
extending the rule can then discover the outstanding question even
if the code later moves.

When revisiting an issue, check what still matters. Another solution may
meet the need or the concern may have lost its purpose. Explain what
resolved it, preserve remaining leads and repair references before removal.
A planned repair alone leaves a defect open.

## Keep the circumstances of a decision

Normally preserve the useful exchanges from a substantial design
discussion. Focus on questions a future investigation might ask. Which
problem prompted the change? What did the owner actually agree to?
Include enough of the question to interpret a short answer. For other
work, choose evidence when reconstructing the sequence would be valuable.

Use `{{command}} journal export --help` to select observations and native
transcript ranges. Inspect the redacted result under the project's
publication policy. Check attribution and flag gaps or later corrections.
Commit the selection under .knowledge-architect/history/ and remove it
in a later commit. Keep both commits through integration. If the project
squashes changes, agree on a lasting location first.

A historical exchange can explain how an idea arose. Preserve the reasons
that still justify a choice in the maintained record itself.
