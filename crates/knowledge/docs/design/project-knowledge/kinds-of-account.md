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
| Grounding | What was observed, reported or inferred, on what evidence and under which conditions? |
| Domain-specific register | What should I understand about a subject with its own audience, such as a scientific method used by the software? |
| Issue | What remains unresolved or worth pursuing after the session or proposal that exposed it? |
| Working document, such as a plan or an assessment | What are we trying to accomplish in this undertaking, what have we settled and what remains open? |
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

## What can a reader rely on when a design runs ahead of the software? `subject:design-ahead-of-implementation`

A team agrees that every query should refuse a broken record. Someone
designing a new query needs that agreement today. Someone calling an
existing query needs to know that it still accepts one. If the design
waits for the implementation, the first reader copies the old behaviour.
If the design states only the agreement, the second trusts a check that
nobody has written.

### Three questions with independent answers

| Question | What the answer establishes |
| --- | --- |
| What did the project decide? | The direction new work should respect. Keep a proposal still under discussion in a plan. |
| What can a caller use now? | Which behaviour exists and where the agreed change has yet to take effect. |
| Has anyone undertaken the rest? | An issue or a plan, if there is one. |

An agreed design can enter the record before the software follows it,
even when none of it is built. Explain present behaviour next to what remains
and mark that passage with `tag:implementation-gap`. The mark states
an accepted difference. It gives no priority or deadline and does not
promise that anyone will do the work.

Recording an agreement in the present tense can mislead readers into
relying on a guarantee the software cannot yet fulfil. Keeping it
only in a plan until implementation has costs too. Reasons fade,
an abandoned plan takes findings with it, and a contributor elsewhere
has no reason to open the plan. Marking only the exceptions answers
the first concern while keeping the reasoning discoverable. The remaining risk is a mark
someone forgets to add or to remove, which no check can detect.

### A gap differs from a defect

Ask what the software was expected to do when the difference arose.
If it already had to meet the expectation and someone finds that it
does not, investigate a defect. Agreeing on the repair does not turn
the failure into a deliberate difference. A new rule that leaves
earlier work acceptable creates no gap in that work either.

### Why the mark does not spread

An argument relying on a marked design may use only the part that
works. Marking the argument too would misdescribe it, and following
further premises would bring limits with less and less to say to the
reader. Show the marked headings of a direct premise beside the
argument and let the reader judge. See `design@knowledge@direct-reliance`
for what a declared premise asserts.

### What removing a mark should tell us

The work may be complete, the project may have changed its mind, or
an edit may have lost the only account of a limitation. The disappearing
mark looks the same in each case. If only part of the work lands, narrow
the passage to what remains. If the direction is dropped, reconsider the
design and the arguments that use it. Removing the mark alone would
turn an abandoned intention into a claim about the software.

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

### Why keep the problem and response together?

A reader questioning a solution needs to judge it against the problem.
A reader starting from the problem needs to know how far the current
response solves it. Giving each half a separate register would force
both readers to assemble the argument. If several solutions address
the same difficulty, explain what they share where a reader can compare
them. Give an independently useful explanation its own subject.

Distinguish what prompted the original change from what justifies
keeping it today. A workaround introduced for one caller can acquire
other users. Removing the first caller settles only the original need.
Explain the remaining dependency even if the original motivation is
unknown. Conversely, recovering the original motivation leaves open
whether the cost is still justified. A new capability can start with
an opportunity. Inventing a past failure to explain it gives the reader
a false premise.

### Why revise the explanation instead of keeping every decision current?

A frozen decision preserves what people knew when they chose. That
matters when investigating an earlier release. For someone designing
a replacement today, a sequence of superseded decisions creates a
different task. They have to reconstruct which objections still apply
and whether a later choice answered them. The owner expects the volume
agents can produce to make that reconstruction particularly costly.

Keep earlier states in version history. Carry forward the problems,
constraints and rejected alternatives that still inform today's choice.
A commit message can explain how to interpret one transition. A reader
who needs the reason to work on the present design should be able to
find it without identifying that commit. See `design@knowledge@explain-the-present-state` for how to tell the two apart.

### How should a rejected alternative survive?

Keeping rejected approaches apart can prevent someone from confusing
them with the current solution. It also hides a comparison from the
very reader reconsidering that solution. Keep the comparison beside
the choice and explain which conditions ruled the alternative out.
When several arguments depend on the comparison, give the shared
question its own subject. See `design@methodology@rejected-alternatives-stand-beside-the-choice` for
the transition from separate collections.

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

A record that grows with the number of questions the project handles
can remain useful. One that grows with every occasion someone answered
the same question makes the current answer harder to find. Look first
at what a reader would have to search through, reconcile and maintain
before imposing a limit on the size of an explanation.

Independent arguments can explain different sides of one tradeoff.
The owner observed that splitting on each change of argument encouraged
repetition and chains of references. A search could return just one
side. Keep the explanation together until readers can use its parts
independently. A larger account can still be easy to navigate if the
reader can see its outline.

Once the parts can be used independently, divide it. The owner wants an entry focused on one
subject and understandable without its neighbours. That helps an implementer, and a reviewer who checks a result against the designs. That someone
opens several entries for the whole picture is hardly a cost, and alone no reason to merge them. Citations of a part show that
readers come for it. A part without any can still deserve an entry.

A discussion follows the order in which participants discover and
resolve questions. The owner recalls that trying to preserve those
divisions in the record sometimes led to further splits during review.
The review measurements in
`grounding@methodology@counts-on-the-old-rules-for-decisions` record seven disputes about
whether an entry contained one decision. Other difficulties contributed
to the review effort too. A later reader may need several of the
answers at once, or approach one part of a broad discussion independently. Give that reader an address for
the explanation they can use and landmarks for navigating its parts.

The split of the Git file walk in “The head on git's walk is split
into four heads” illustrates the other direction. A reader investigating
why a tracked but missing file stays in the inventory and one deciding
how to spell a declared path could use different answers. Callers could
then cite the part they needed. That is a reason to separate those
explanations even if the choices were made together. Compare
`design@methodology@subjects-follow-the-question-a-reader-brings` for a case where callers
still needed the whole definition.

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

## Why does the record explain the present and not how it came about? `subject:explain-the-present-state`

### What does a reader come with?

Someone who opens a design wants to know why the project is as it is, and what would go wrong if they changed it. An account of a change
answers someone else, who holds the diff and asks why the new version differs. In the owner's words of 28 December 2026, the why to record "is about "why is it
this way now" and not about "why this is different from 5 commits earlier"". They think that this "might be the most important property needed for a design record that lasts and
keeps growing in a useful direction in the long term".

Accounts of changes make a record worse the longer it lives. Every piece of work can add one, and none replaces another. Each describes a state that nobody will meet again.
The present reason has to be found among them, and the reader has to work out which statements still hold. A newcomer also copies the form of the entries they read. The diff and
the commit message keep the change already, as `design@knowledge@design-subjects` says of earlier states.

### Judge by the route and not by the tense

The owner's test is whether the text would "hold for the current state, even if we had reached the current state by a completely different route". It tells a writer what to write,
and it lets through what teaches something about today.

| Another way | Why we do not rely on it |
| --- | --- |
| Forbid the past tense, dates and words such as "formerly" | It is easy to check and hits the wrong thing. A dated measurement is refused, reviewers send back single words, and an account of a change passes once its verbs are in the present. |
| A check that reports such words | The same, and agents would reword around it. "No longer" is also how one describes a state of a running program. |
| Forbid all history, experience included | A failure that someone could repeat is often the best reason for a design. |
| Allow history that explains a design, and say no more | Agents then tell the change beside the experience, since both seem to explain. |

The owner finds no reason to forbid dates. They would "strongly recommend avoiding past tense", since "it is rarely a good sign". So Record tells writers to avoid it and to ask the question again where they find it, and does not make it a fault.

### A lesson does not depend on the route

"We used to refuse such slots, and they were never used again" mixes a change with a lesson. The lesson holds however the project came here, so it can stand in the present: refusing such a slot takes it out of use for good.
Whoever wants to add the refusal reads why not, and needs no knowledge of the earlier version. This costs something. The present form no longer shows that it happened and was not only expected. So Record asks to
say so, and to tell the event where its circumstances decide how far to trust it.

Read to the letter, the test would also remove "nobody compared other numbers" or "the owner preferred the shorter name", since on another route someone might have compared. A reader needs these to know how firmly the choice
stands today, so Record names them as part of the present.

### Why both the writer and a reader are asked

Agents write this way by habit, per `habit@agents@tells-the-change`. The writer has the diff in mind, so each sentence about it seems useful. A rule for writers does not hold by itself, per
`grounding@knowledge@accounts-of-changes-in-the-record`. So the reviewer of the record reads the result before the diff, and sees what makes sense only with it. After the diff they
share the author's blindness.

A reviewer alone would have too much to send back, as the owner expects. So Record teaches how to begin, with the question of a newcomer, and gives the change a place of its own in the commit message. An
agent that is only told what not to write still has the account in mind and nowhere to put it. We expect that a right place for it makes the wrong one less likely, and it may not work that way.

The teaching helped in `grounding@knowledge@trial-of-writing-for-the-present`, with writers who had just read it. Whether the two together are enough in long sessions is open, per `issue@knowledge@entries-that-tell-changes`.

### Repair an entry when work touches it

An entry that tells changes is repaired by whoever works on it, since they know its subject. A sweep over the whole record would make the losses of `habit@agents@loses-conditions-in-a-rewrite` likely, because
most such passages hold a lesson or a condition as well. Files where such accounts prevail deserve a pass of their own, since they are also the examples that others copy.

## What makes the evidence reusable outside the argument? `subject:grounding-subjects`

### What can the reader take from the evidence?

Grounding preserves what an investigation supports and where that
support ends. The question can concern our own project or something
outside it. Running Git locally can teach us about Git. An owner's
report from another machine can teach us about our own software.

| What the reader finds | What remains to judge |
| --- | --- |
| An observation under specified conditions | Would the result carry over to another case? |
| An attributed report | What did the witness experience and which parts are their explanation? |
| An interpretation or hypothesis | How far does the evidence support it and what other explanations remain possible? |

An owner can report that a session missed a constraint. A proposed
cause can help the next investigator even if we cannot establish what
the session received. Preserve the difference. Someone correcting the
hypothesis should be able to keep the report.

An operating assumption identifies a condition the project chooses
to rely on. A design explains what to do about it. Two teams with the
same measurements might reasonably choose to support different cases.
Keep the recommendation in the argument for the choice. See
`design@methodology@reuse-investigations` for what to check on reuse.

### Who will need the finding?

Someone investigating how to recover a missing conversation can use
`grounding@harnesses@codex-history-discovery` even if the implementation
that prompted the comparison has gone. Searching for the original
decision would require knowing who used the finding and why. Give
reusable evidence an address under the component that studies the
question. An observation needed only to understand one choice can stay
with that argument.

Ask who could use a finding if the proposal went away. A costly result
can deserve an address before anyone cites it. Several consumers may
share a home for the evidence in a parent component. When retiring a
component, follow uses outside it. Removing our agent skills left
worktree selection and transcript search pointing to an unnamed past
investigation. A reader could find neither the trial conditions nor
which claims came from a manual. The surviving findings now have a
home in `grounding-area@harnesses@claude-worktrees`.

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
strategies supplies no evidence of a successful run on Windows.

Different parts of a survey can be checked at different times. A single
verification date can lend an old observation the apparent freshness
of yesterday's correction. Keep versions and dates beside the relevant
evidence. Correct an invalid measurement and examine what used it.
A new version can instead limit the reach of a sound earlier result.

The applicability marker has a concrete use. When an argument declares
direct reliance, a reader opening it can see the titles of the marked
qualifications. Absence of a marker gives no assurance of generality.
Classifying every sentence by type of evidence would still leave the
reader to judge its force. Keep those distinctions in prose. See
`design@knowledge@direct-reliance` for the consequences of declaring
a connection.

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

### Who needs the same account?

Suppose a solver substitutes another approximation near a boundary.
A scientist interpreting the results needs to know where this happens
and what it means for those results. Developers implementing the method
need that same account. Two independent descriptions can drift even
when each reads well. Keep one reference that both audiences can use,
distinguishing the proposed method from what a particular release
computes. Explain the engineering tradeoff in solver design and the
conditions and results of a convergence study in grounding.

Spanning components is a clue. A shared engineering problem can still
belong in a parent's design. Conversely, one component can maintain
a reference work that makes sense independently of the component.
Ask what readers would keep developing together if the implementation
changed. A collection of reports assembled for one investigation may
only need to accompany the work.

### Recognising a reading worth recording

The Thaum finding in “Record two end-of-session findings” concerned
an implementation exposing a life total to every viewer. The rule
as reported there required the value to be trackable. The inference about visibility
had gone unrecorded. A collection of interpretations can give projects
a place to settle such readings independently of any one application.

Ask which step between the written rule and its implementation
another developer might take differently. Recording that inference
lets a future contributor challenge it before applying it elsewhere.

### Which distinctions need separate identities?

| What varies | How to represent it |
| --- | --- |
| The kind of knowledge readers seek | Declare a register. Use the subject shape for related explanations. A file register suits individual documents with common fields. |
| Where the collection belongs | Attach it to the relevant components or give it a named location. A location can put its only register directly at its own path. |
| How readers navigate one collection | Arrange subjects in areas. Splitting an area changes the reading map while citations to the subjects remain valid. |

Start with the subject shape for explanations. File registers still
suit independent documents such as issues. We are retiring
heading-based custom registers for this use step by step, because their
entries can carry neither a warning nor a declared reliance. They still
work, and `issue@knowledge@retire-heading-registers-for-explanations` says what to
establish before removing them.

### What does a project's own explanation share with a design?

Thaum, a project of the owner, records how it reads the rules of a card
game. Someone about to change one of these readings asks which designs
were built on it. A plain list of citations leaves them to open each one,
since a comparison looks the same as a dependence. Someone else asks which
readings a new card could upset. In Thaum's commit 80693b4d there were 83
readings, and 36 of the 38 standing warnings about the rules guarded one of them.

Neither question depends on what the collection is about. So every register of
subjects can declare reliance and serve as a premise, and a project's
own subject can carry a warning. The inventory shows internal headings in
each of them, because a title can hide the condition that matters.

An implementation gap stays with design. When the engine falls short of
a reading, the reading is still right. The design that applies it is
where a caller looks for what works today.

### Why leave a project's own classification to its headings?

Thaum also gives each reading a status. One of them, `ambiguous`, means
that nobody chose a reading and code must depend on neither. A design can
rely on exactly that. A warning cannot say so, because it announces what might change
later. We keep such a vocabulary apart from what every register shares,
because warnings and reliance mean the same whatever a register holds.
These words depend on the project.

The project can define its words in the opening of the register and start
each subject with a heading that gives its status. `show` delivers the opening
with every subject, and the inventory shows the heading. We tried this on
Thaum's readings, where someone scanning the list could tell the undecided
ones. Nothing checks the words, and listing the readings that share one takes
a search of the inventory. Metadata on subjects would do both. Nobody
has established yet that a project needs it.

### What an existing schema protects

Before changing an existing register, identify what the current shape protects. For
example, Thaum's file register checks a common status vocabulary and
sections for rules, reading and consequences. Requiring a schema for every explanation would make
authors predict the distinctions their readers will need. Before adding configurable
fields, establish which distinctions that project's readers and tools
actually need.

Making each topic an anchor would let several topics each have a
subject called *movement*. It would also turn an editorial subdivision
into a new namespace for paths and records. A contributor reorganising
one explanation would have to find out which citations now mean
something different. Keep subject identifiers unique within one
register at one anchor. Where collections really have independent
identities, separate locations let each use its own names.
