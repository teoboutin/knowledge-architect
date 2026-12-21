# Kinds of account

## What does a reader come here to learn? `subject:kinds-of-account`

An investigator who finds a proposed remedy in an issue needs to know
whether the project has decided to implement it. A reader who finds the
issue closed may still need the reason the remedy was unsafe. Choosing
where to look and judging what to rely on are separate decisions.

### Choose a starting point by the question

| Account | What a reader comes to recover |
| --- | --- |
| Design | What problem does the project address this way, why does the solution fit and what could change the judgement? |
| Grounding | What has been established, on what evidence and under which conditions? |
| Domain-specific register | What should I understand about a subject with its own audience, such as a scientific method used by the software? |
| Issue | What remains unresolved or worth pursuing after the session or proposal that exposed it? |
| Plan | What are we trying to accomplish in this undertaking, what have we settled and what remains open? |
| Roadmap | What should we undertake next, in what order and why? |
| Historical material | What happened and how did we arrive here? |

A writer can use the same questions to decide where another contributor
would look. An observation in a report can be easy to recover for
someone studying that investigation yet invisible to someone choosing
the next defect to fix. An issue keeps the unresolved observation
discoverable even if the team abandons the proposal.

### What does the passage establish?

An issue can document a reproduced failure, suggest a cause and sketch
a remedy. Reproducing the failure establishes neither the cause nor the
merits of the remedy. Preserve the lead with what would help examine
it. Presenting the sketch as the condition for closure can cause someone
to implement it without questioning the diagnosis.

A plan can settle an interface while exploring several implementations.
Writing down an incomplete explanation can itself expose a mistake.
Requiring every note to meet the standard for a maintained explanation
would discourage exposing just those gaps. Conversely, someone reading
a settled interface in a plan still needs to check what actually shipped.

### How long will someone need the answer?

Consider measurements made while choosing an import strategy. A working
document can compare trials and identify a suspected bottleneck. A
maintained explanation should tell a later designer under which
conditions the limit holds and how it affects the present design.
Historical material can show which early result led the team astray,
even after the team has corrected its explanation.

These uses can overlap. An active plan or issue needs upkeep. An old
report can remain excellent evidence about an earlier version. Preserve
what still helps someone understand the project today where they will
look for it. Keep the course of the investigation separately when it
helps explain how a conclusion arose. A finding can also enter the
record directly without a plan or a separate archive.

## Keep an engineering problem recognisable when its solution changes `subject:design-subjects`

A decision can cease to apply while the problem that motivated it
remains. When we replaced installed skills, we could account for where
the instructions about checked references went. We still left a reader
able to encounter a reference before learning how to interpret it.
Tracing the fate of each old instruction missed the question that
mattered. What must a newcomer know on first encountering a reference?

Make a **subject** the unit someone can cite and read to understand one
such question. Include the opportunity or difficulty, the response,
why it fits and what could change the judgement. A replacement can then
revise the response while preserving what we learnt about the problem.
If the difficulty came from the old solution itself, reconsider whether
anything still needs to address it.

### Recover the problem before retiring its solution

A successful solution can hide the difficulty that made it necessary.
Before replacing an implementation, removing a check or rewriting a
method, ask what would become difficult or go wrong without it. Look
for the original concern in the record, tests, issues or history.
Check who still depends on the result and which conditions have changed.

Examine what the old solution itself made harder. Some problems leave
with it. For each concern that survives, follow a concrete case through
the replacement to the point of use. Decide whether another mechanism
already handles it, whether the remaining risk is worth accepting or
whether something still needs to change.

Ask separately what solving the problem taught us. A requirement
can disappear with the activity that needed it while an observation
about how people carried it out remains useful. Keep the observation
with its conditions where it informs a live question. If only the
sequence of events matters, historical material may suffice. See
`design@knowledge@experience-into-guidance` for the particular risk
when replacing instructions.

### Where the replacement has to work

Consider teaching the syntax of checked references during setup.
Someone joining an established project may never run setup. Follow
a reference from the first document that newcomer encounters. What
would tell them how to read it there?

### How much belongs in one subject?

Independent arguments can explain different sides of one tradeoff.
The owner observed that splitting on each change of argument encouraged
repetition and chains of references. A search could return just one
side. Keep the explanation together until readers can use its parts
independently. A larger account can still be easy to navigate if the
reader can see its outline.

A discussion follows the order in which participants discover and
resolve questions. The owner recalls that trying to preserve those
divisions in the record sometimes led to further splits during review.
Other difficulties contributed too. A later
reader may need several of the answers at once, or approach one part
of a broad discussion independently. Give that reader an address for
the explanation they can use and landmarks for navigating its parts.

### What a title can hide

A search for work on changelog refusals once passed over a title about
the resolver. The reasoning also applied to the writer and checker
explaining the same refusal. The repair made one operation determine
the cause and supply the explanation to both callers. Someone choosing
what to read needed a clue to this wider application.

Require an internal heading so authors can expose distinctions inside
a subject to someone scanning an outline. Leave the titles and order
open. Prescribing a section for alternatives, for example, would invite
an author to invent one even when the important distinction was between
two applications. A heading can expose a premise to a searcher. Only a
reader can judge whether it helps.

## What makes the evidence reusable outside the argument? `subject:grounding-subjects`

Someone investigating how to recover a missing conversation can use
`grounding@transcript@codex-history-discovery` even if the implementation
that prompted the comparison has gone. Searching for the original
decision would require knowing who used the finding and why. Give
reusable evidence an address under the component that studies the
question. An observation needed only to understand one choice can stay
with that argument.

### Let the reader find the relevant part of a survey

The same survey can establish several things independently. Which
runs can share a cache and which checks permit a merge both concern
GitHub Actions. They send readers to different evidence. Give each
question a subject. Supply the survey's shared sources and circumstances
in its area opening, so either route brings them to the reader.

A component carries a grounding register even before anyone has
written an account. Create its map during setup to make the destination
obvious. An absent directory also describes an empty register. Once
material exists, require a map so that following it cannot silently
miss an area.

### Warn a reader about extending a finding

A local result can be accurate yet insufficient for the next use.
An applicability heading lets a reader spot which condition might
matter before pursuing the evidence. In the transcript comparison
the installation and version matter. A source comparison of cleanup
strategies supplies no evidence of a successful run on Windows. A date alone would reveal
neither distinction. Leave the wording to the author and keep the
evidence and its limits together.

## When does a collection need its own register? `subject:custom-registers`

A scientific project can explain a numerical method to its users
and cite the same explanation when discussing its implementation.
A game designer can describe the intended experience of movement
before anyone builds the controls. Both collections make sense to a
reader who knows nothing about the program's components. Hiding them
in implementation design makes them harder to find and encourages a
second version for users or designers.

### What question does the collection answer?

Give an independent body of knowledge a name readers can use in
citations. A game design subject can describe how momentum should feel.
Keep measurements of how players actually steer in grounding and the
reasons for a particular input filter in software design. Each can
change while the other two remain useful. Link the accounts where a
reader needs to compare them.

A team can abandon a plan for implementing the controls and still
stand by its intended player experience. Keeping that intention only
in the plan risks losing it when the plan retires. Stating it as
current behaviour can mislead players and testers. A game design
register lets the team revise its intentions on their own terms and
compare each implementation with them.

### Which distinctions need separate identities?

| What varies | How to represent it |
| --- | --- |
| The kind of knowledge readers seek | Declare a register. Use the subject shape for related explanations. A file register suits individual documents with common fields. |
| Where the collection belongs | Attach it to the relevant components or give it a named location. A location can put its only register directly at its own path. |
| How readers navigate one collection | Arrange subjects in areas. Splitting an area changes the reading map while citations to the subjects remain valid. |

Making each topic an anchor would let several topics each have a
subject called *movement*. It would also turn an editorial subdivision
into a new namespace for paths and records. A contributor reorganising
one explanation would have to find out which citations now mean
something different. Keep subject identifiers unique within one
register at one anchor. Where collections really have independent
identities, separate locations let each use its own names.
