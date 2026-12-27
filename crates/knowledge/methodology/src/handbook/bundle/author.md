# Author instructions for agents

Use this method when designing, writing or evaluating standing
instructions, including project additions and reusable worker briefs.
For a single assignment, use the method for the work you are
commissioning. See [Investigation](handbook:methods/investigate.md) for a
search, [Review](handbook:methods/review.md) for independent scrutiny and
[Planning](handbook:methods/plan.md) for an implementation handoff.

%% The timing matters. See `design@methodology@authoring-occasion`.
- Before you edit sources or publish an addition, read the opening of [Maintain the handbook](handbook:references/handbook.md) and
  [how to add to it](handbook:references/handbook.md#add-to-the-handbook).
- Use the [instructions role](handbook:roles/instructions.md) to examine the delivered text against the criteria here.

## Essential responsibilities

%% See `design@methodology@configured-workflow`.
{{fragment:mandatory}}

%% Each line that has a section of its own links to what says how to do it, per `design@methodology@methods-gathered-by-subject`.
- [**Identify the occasion.**](#how-will-readers-know-when-to-use-the-guidance) Tell the intended reader how to recognise
  when the instruction applies, early enough to act on it.
- [**Make the obligation clear.**](#what-must-the-reader-do) Say what the reader must achieve,
  which actions are essential in their own right and which choices
  remain open.
- [**Give the reader a way to succeed.**](#how-can-the-reader-reach-the-result) Supply a way to reach the result
  and to tell whether it serves the purpose. Account for what the reader
  can reasonably be expected to know.
- [**Preserve the meaning in the presentation.**](#which-instructions-belong-together) Keep conditions with
  the actions they govern. Separate independent instructions so a reader
  can find and apply each one on its own.
- **Resolve conflicts with existing responsibilities.** Surface the
  conflict with the owner. Workers raise it with the main session.
  If the owner decides on a standing departure,
  identify the affected responsibility, the owner's decision and its scope where
  future readers will encounter the conflict.

To change, shorten, move or remove an instruction, or to reorder a page, see
[When you change or remove an instruction](#when-you-change-or-remove-an-instruction). When you add much to
a page, read the opening of that part too.

%% See `design@knowledge@value-of-guidance` and `design@methodology@instruction-admission`.
## What would help the reader?

Start with a situation the reader faces. What could they recognise,
understand, decide or accomplish with help? What would they otherwise
have to establish again? You can offer a useful technique before anyone
has failed for lack of it.

%% See `principle@would-it-think-of-it`.
**Ask whether an agent would think of it, and not only whether it knows it.** An agent knows most techniques and most
kinds of question. It seems to raise few that nothing in its context points to, and nobody notices what it left out.

| Does it know? | Would it think of it here? | What helps |
| --- | --- | --- |
| No | No | The fact, or how to do it, where the choice is made |
| Yes | No | A short prompt where the choice is made, without the explanation |
| Yes | Yes | Nothing |

You have the subject in mind, so it looks obvious to you. Give a case to a fresh agent without the passage, or look in transcripts at what agents
did there. Keep prompts few. Each takes attention from the others, and a reader can work through a long list and look for nothing else.

These questions help with proposals, repairs and decisions about what
to keep. Use them where the choice is difficult. They require no
written assessment of each passage.

| Question | What to examine | Example |
| --- | --- | --- |
| Need | The situation and what would improve for the reader | A new contributor has to locate the standards governing a change. |
| Contribution | What the passage adds to everything the reader already receives | A map relates each kind of standard to the place to find it. A directory listing alone leaves the contributor to infer that relationship. |
| Delivery | Who needs it and when they can use it | Give newcomers the map at entry. Offer the detailed procedure for changing a standard when that task arises. |

Something worth preserving can belong elsewhere. “The upstream issue
is still open” can go stale in the project introduction. If the issue
explains a workaround, describe the affected behaviour in the relevant
design subject. Explain how to tell when it is safe to remove the
workaround. Point to the subject from the code.

If you cannot tell what a passage contributes, try
[what its reader would lose without it](#what-would-the-reader-lose-without-this-passage).

### What explains a difficulty?

Suppose a change left a design subject untouched. First ask whether
the change actually affected what a future reader should learn there.
The contributor may have been right to leave it alone.

If something important is missing, trace what the contributor received
and what they did. For a worker, compare the published role with the
actual brief. For a session, look in the transcript for the instructions
available before the choice. If a direction never arrived, investigate
delivery before adding another reminder to the same place.

Even when the text arrived, several explanations can fit the observation.

| Possible gap | What to investigate | A response to explore |
| --- | --- | --- |
| Knowledge | Did they know the subject existed? | Point to it where the relevant code is maintained. |
| Activation | Did they recognise that this change called for revisiting it? | Describe a recognisable trigger, such as changing the conditions under which a workaround is safe. |
| Interpretation | Did they read “record the decision” as “report the change in the commit message”? | Contrast what a future maintainer needs with what a reader of the commit needs. |
| Capability | Could they find the other subjects that depend on the changed assumption? | Show how to follow references or make those dependencies visible in a tool. |
| Conformance | Did they understand the responsibility, have the means and still omit it? | Examine competing demands and the distance between reading and acting before adding a reminder. |

A missing edit alone cannot tell you which happened. If the explanation
is uncertain, say what you suspect and what would distinguish it from
the alternatives. Compare changing the text with simplifying the work,
improving a tool or leaving the matter to judgement.

%% See `design@methodology@evidence-scope`.
A reminder can help when someone knows the rule but has no cue to act.
For example, a tool could display a warning just before a destructive
operation. If the reader already saw a warning and misunderstood what
was at risk, investigate the wording or the operation itself.

### What supports the proposal?

| Proposal | A way to support it |
| --- | --- |
| Repair ambiguous wording | Show how two plausible readings change what readers believe they owe or how well they can decide. |
| Address a difficulty seen in practice | Describe the observation separately from your explanation of its cause. Explain how the change addresses that cause. |
| Teach a technique | Show how it works, where it helps and where its limitations matter. |
| Prevent a possible failure | Trace how it could happen under intended conditions, what it would cost and why the precaution is proportionate. |
| Require an action | Explain what would be at risk if a competent reader could choose another approach. Consider what following the requirement could itself break. |

A reasoned prediction can justify offering help. When reporting
what a change achieved, match the claim to what you observed.

- **Delivery.** Inspect the instructions a worker received. A passage
  in the published handbook can still be missing from the assignment.
- **Instruction following.** Look for the action in the worker's
  exchange. One instance tells you little about reliability.
- **Engineering quality.** Examine the consequences in real work.
  A reviewer can follow every step and miss a consequential defect.
  Compare what reviewers detected or missed on similar changes.
  What else could explain a difference?

Try a case where the proposed instruction and an existing one both
apply. Can the reader satisfy both? If you keep adding exceptions for
individual cases, look for a common decision you could teach instead.

Use these arguments when discussing the choice. [Record](handbook:methods/record.md)
reasoning that future contributors will need. Include in the instructions
the reasons their readers need to exercise judgement. Leave a comment in the source too, so that
[a later editor](#what-could-a-later-editor-remove-by-mistake) does not remove by mistake what you add.

### What does it cost to follow the guidance?

Consider a guide to mutation testing. A worked example can help a
developer check whether a test catches the fault they fear. Requiring a
mutation for every edit can make someone invent a fault just to exercise
a trivial registration change. Each step in the procedure can have a
clear purpose while the procedure as a whole wastes effort.

Weigh existing and proposed instructions alike. The more work they
impose, the more often they reach readers and the more alternatives
they rule out, the stronger the case for them needs to be.

%% See `design@knowledge@value-of-guidance`.
Consider four forms of economy. A short instruction can impose hours
of work. A detailed explanation can save every new reader a search.

| Form of economy | What to ask | What to try |
| --- | --- | --- |
| Knowledge | What would a future reader lose if we omitted this? | Keep a limit readers might never think to check. Remove obsolete advice once you know what still depends on it. |
| Work | What will following the instruction cost each time? | Try another way to achieve the purpose. Could readers choose the technique when it helps? |
| Delivery | Who needs this knowledge, and when? | Offer the worked example on demand. Check that someone facing the problem would recognise when to look for it. |
| Expression | Can we say it more clearly with fewer words? | Read the shorter version alone. Can you still tell which action follows under each condition? |

Try shortening last. A reader who misses a qualification may have
no reason to look for the longer explanation. Keep separate steps
or a table when combining them would hide a choice or suggest that
one condition governs several unrelated actions. See [what survives an edit](#what-survives-an-edit)
for how to check the result.

If a better approach would change a commitment, bring the tradeoff to
the owner. Keep the commitment in force until the owner changes it.

## How will readers know when to use the guidance?

Start where the reader first has to make a choice. What can they
observe then? Describe that situation in the pointer they will see
before deciding. Use words they know before learning the technique.

An optional technique needs a recognisable occasion too. “When you
doubt the tests” assumes the reader already suspects a problem.
“A deliberate change in behaviour left every test passing” gives
them a reason to examine what those tests can detect. Leave the
choice of how to investigate open.

%% See `design@methodology@what-a-method-keeps`.
If a step goes wrong without another page, tell the reader to read that page before the step, and what it
gives. “See” only offers it, and agents often pass over an offer.

For a project addition, read the assembled method. An addition comes
at the end. If it changes an earlier choice, give readers a reason to
consult it before they act, for example in the project introduction.

%% See `design@knowledge@methods-together`.
## How will this method work alongside others?

When the connection is unclear, try following a real example. Ask who
makes the choice, what they already know and what they can recognise at that
moment. Try entering the example from another task. Someone repairing
a defect found in review might be the first to encounter the problem
your method addresses.

### Which methods contribute to the same choice?

**Combination** means drawing on several methods together. Explain what
each contributes while the reader can still use it.

Suppose your project adds a method for interpreting an external
specification. During design, two readings of a rule imply different
behaviour. Investigation helps establish what the specification says.
The project method explains how to weigh conflicting passages. Design
helps the owner judge the consequences and identify what a future
contributor will need to understand.

Someone starting from design might never think to look for a method
called “interpretation”. Describe when to use it in the
[handbook sources](handbook:references/handbook.md). For example,
“Use during design or repair when two readings of the specification
would change which inputs we accept.”

The generator includes that description in the catalogue in AGENTS.md.
Someone encountering the ambiguity hours later may have forgotten the catalogue. Where could you reach
them again?

An addition to Design could show how to compare the two readings.
A worker sees that addition only if they open Design. If they need
the technique before they would think to look there, point to it
in their role or assignment.

### What depends on the answer?

**Chaining** means one activity supplies a result another needs. Name
the result and explain what depends on it. In the same example, a test
that declares one input invalid would commit the project to a reading.
Until that choice is settled, the developer can still prepare examples
that show how the readings differ.

Work out what could send the reader back. Trying the examples may
reveal that the proposed distinction is impossible to observe. Explain
what would call the interpretation into question and who can settle it.
If the owner chose the behaviour, a developer can show why it may
fail and bring the choice back to them. Identify which independent
work can continue.

Requiring all design to finish before anyone tries an example would
delay the very discovery the designer needs.

### Where does the reader’s question change?

Follow one case through your chapters. Suppose someone asks for more
digits on a display.

- **Design.** What precision do the measurements support? Check how
  import, calculation and display each interpret uncertainty.
- **Recording.** Once that interpretation is settled, where can
  maintainers of all three find it? Explain the rounding choice
  beside the display design and point to the shared interpretation.

Give each chapter the part that answers its reader’s question.
To see how these chapters divide the work, compare
[Recognise an emerging area of knowledge](handbook:methods/design.md#recognise-an-emerging-area-of-knowledge)
with [Which area and component should hold this explanation?](handbook:methods/record.md#which-area-and-component-should-hold-this-explanation).
If several chapters need revision, [planning](handbook:methods/plan.md)
can help coordinate the edits.

%% See `design@methodology@guidance-selection`.
### What should a reader get from one chapter?

Try a case with the published instructions, including project additions.

| Question | Where to help |
| --- | --- |
| Would someone recognise the need to think about this? | Describe the occasion in AGENTS.md or the method that raises the question. |
| Can they handle an ordinary case correctly? | Keep the reasoning and qualifications needed for that decision in the method. |
| Can they handle a difficult or specialised case? | Where they can recognise the difficulty, point to a reference that teaches the technique. |

Around 30 KB of published text, look for a useful split. A project
addition can push a chapter past a tool's limit. The limit varies
with the tool and the text, so treat size as a prompt to investigate.

Try opening the assembled chapter through the tools readers use.
Check for missing ranges, including in the middle. If a normal read
loses part of it, look for a distinct question readers can pursue
separately. Keep enough context to make the ordinary case intelligible.

### How will the explanation reach each reader?

Read the chapter straight through. Can someone explain when to use the
method, how it helps and where another method takes over? Then try the
passage from the point of view of someone who receives only a worker
brief or returns to the work much later.

| Situation | Way to reach the reader |
| --- | --- |
| Different reviewers need the same technique | Share a fragment if its explanation works in full in each role. Read each assembled role to check its assumptions and exceptions. |
| A writer and reviewer need the same standard | Name the method and what to judge against it in the role. Give a path in the reviewed checkout. If the standard changes, ask the reviewer to compare editions. |
| The same idea serves different choices | Adapt the teaching. A designer needs to recognise a shared concern. Someone maintaining the record needs to decide where its explanation belongs. |
| A responsibility arises well after the first reading | Give a cue when it matters. For example, before retiring a plan, correct its account of what was settled and look for knowledge still confined to it. |

A partial summary can look complete. If readers need another passage
to decide, tell them when to consult it and what to look for there.
Check that they can reach it from where they work. A reviewer asked
to read a method as evidence of the project standard still needs the
role to explain how to assess the work.

%% See `design@methodology@review-axes`.
## What could a new reviewer establish?

Start with a shortcoming a contributor would benefit from learning
about. What could this reader examine independently? Give them a way
to expose the problem and explain its consequences. Could an existing
reader use that technique? A distinct role can help when it needs
a different starting point or particular expertise.

For example, a reviewer who reports that the author skipped an optional
comparison leaves the caller guessing whether it mattered. Ask how
the reviewer could discover an error the comparison would expose.
When participation itself was promised, missing the chance to influence
a decision can be the harm even if the outcome works.

A constructive finding improves the caller's basis for deciding.
Requiring a remedy can discourage reporting an unresolved conflict or
invite a premature design. Leave room to establish the problem alone.

%% See `design@methodology@configured-workflow`.
## What must the reader do?

Imagine someone choosing a different way to achieve the purpose. What
would be lost? If the action itself matters, make it an essential
responsibility and explain why. Where several approaches work, offer
them as guidance and explain how to choose among them.

For example, a second reader can challenge an assumption the author
never thought to question. Repeating the author's checks alone can
miss the same assumption. That makes independent scrutiny essential.
Using a particular dispatch command remains a choice.

| In a method about review | What the reader learns |
| --- | --- |
| Essential responsibility | Obtain independent scrutiny before integration. |
| Guidance | For a calculation that changes a scientific result, look for a reviewer who can assess the underlying assumptions. |
| Capability | A reviewer launched by the harness can examine a committed revision in a slot of the worktree pool. |

A project might require a domain specialist for particular calculations.
In that case, identify those calculations and explain the need for that
expertise. A recommendation to find a specialist leaves the choice open.

Group a method's essential responsibilities under a heading of their own.
A project addition can give its own requirements a separate heading where
it appears. If it replaces a suggested technique, say when the local
approach applies and what it still has to accomplish.

%% See `habit@agents@treats-advice-as-optional`. The next section holds the opposite failure, so change them together.
### Did you mean an order, a choice or an offer?

An essential responsibility binds, and only the owner can lift it. Keep it for an action that the project cannot do without. The rest of a text needs its form chosen too. Agents tend to skip what is worded as
advice, and a plain order seems to work better than advice with a long explanation. Ask two questions of each instruction. What is lost if every
agent skips it? Would it be right nearly every time?

| Answer | How to write it | Example |
| --- | --- | --- |
| Something is lost, and it is right nearly every time | A plain order, where the choice is made. Say what is enough. If a reader could apply it too far, add its purpose in a few words. Leave the other reasons in a comment of the source. | Save the output of a failure before you try again. The next run may replace it. |
| Something is lost, and the case decides | Say that the choice is theirs, and name what decides it. | Decide whether a second reader should derive the answer independently. It pays when nobody would notice an error. |
| Nothing is lost | A few words, or no sentence at all | |

An order can be wrong for a case, and the reader can then depart from it. Strictness where the case decides
does more harm than a skipped piece of advice. The form is not everything either. Where a slip is costly, let a second reader or a tool look too.

Read your draft for "consider", "try", "you can" and "see", and ask both questions there. Many of them can stay.

%% See `design@knowledge@agents-stretch-rigid-rules` and `habit@agents@applies-a-rule-too-far`.
### What will agents do with a firm rule?

They follow it, and may also apply it where you never meant it to go.
We required a review of everything that reached the main branch. Repairs
were then reviewed, then the repairs of those repairs, without end. We
also required, for each claim, a test that was seen to catch a mistake. An
agent then ran a mutation on a package manifest, which told nobody
anything useful. We do not know why it did.

Teaching a method often serves better. Explain what it achieves, when it
helps and where it stops helping. The reader can then handle the case
you did not think of. A rule tends to earn its place in cases like these.

| Why require it | Example |
| --- | --- |
| The result must never be missing. | Someone independent examines the work before integration. |
| A mistake cannot be undone. | Ask before publishing a version. |
| It helps because everyone does the same. | Each task has its own worktree. |
| The choice belongs to the owner. | Ask before adding a paid service. |

Agents have other habits that can turn an instruction against its purpose.
Before you settle the wording, read [What agents tend to do](handbook:references/habits.md) and try it
on those that could meet it. They matter too
[when you remove an instruction](#did-it-hold-a-habit-back).

When you do write a rule, say what it is for, what is enough and what stays open. If you
leave out what is enough, doing more always looks safer. That a tool could check something
is no reason to require it.

%% See `design@knowledge@precision-and-discretion`. The words can be clear even when several choices remain.
## How much can the reader decide?

**Precision** concerns how clearly an instruction communicates what
it means. **Discretion** is the room readers have to choose how to act.
You can give detailed help with a choice and still leave it open.

Suppose a project requires review of changes to numerical calculations.
Who can decide whether to involve a numerical analyst? Compare these
possible instructions for a change to the stopping condition.

| Wording | Project requires a specialist | Contributor chooses the expertise |
| --- | --- | --- |
| Vague | You must obtain the right specialist review. | Choose a suitable reviewer. |
| Precise | A numerical analyst must review how the new stopping condition affects accuracy. | You may choose the reviewer. Trace what the stopping condition affects. A numerical analyst can assess errors in the answer. A concurrency specialist can check whether workers stop together. |

In the last example the reader can seek both kinds of expertise or
identify another risk entirely. Naming two possibilities helps them
start reasoning. An exhaustive list could hide a risk the author
never anticipated.

### How can you write a direction that survives a change of premise?

Suppose you are writing a project addition for contributors who
optimise numerical calculations. Your draft says “Run the previous
version and make the new results match.” A reviewer asks what happens
if the previous version gives a wrong answer.

Before rewriting, separate the choices hidden in that sentence.
Suppose you investigate and establish the following project policy.

| Question for the author | What to establish in this project | What to put in the instructions |
| --- | --- | --- |
| What is settled? | The project requires an accurate result. The previous version was a convenient way to check it. | State the accuracy requirement or point to its definition. Explain what comparing versions can establish. |
| What may the reader judge? | The contributor may choose how to check correctness. | Offer techniques and their limits. Show when the suggested comparison needs independent evidence. |
| What remains unresolved? | The project has yet to decide whether users must be able to reproduce earlier errors. | Name the event that would raise the question and who can settle it. Avoid deciding it implicitly through the verification instructions. |

Given those answers, you could write the following.

> You must verify the optimised calculation against the accuracy limits
> in its specification.
>
> Comparing versions can help locate changes worth investigating.
> Agreement between versions can hide a shared error. If you suspect
> one, try a small case with a known answer.
>
> If correcting an error would change a published result, you must
> consult the owner about reproducibility before changing that behaviour.

Try a different project policy. If exact reproduction is itself a
commitment, the comparison now serves a separate purpose. Preserve
that requirement even when you change the advice on checking accuracy.

When you cannot tell whether a choice is open, [investigate](handbook:methods/investigate.md)
the commitments first. If a necessary decision is missing, use
[design](handbook:methods/design.md) to establish who should make it.

For help assessing a passage that readers interpret differently,
see the [instructions role](handbook:roles/instructions.md).

%% See `design@methodology@teaching-a-method`. The construction is the point of the example.
## How can the reader reach the result?

Start with a case the reader will face. Imagine they accept the aim and
recognise the problem. What might they still have to invent before they
could do anything useful?

Consider an author teaching someone to separate decisions from external
effects in code.

| What the passage supplies | Example |
| --- | --- |
| Intended outcome | Make the decision logic easy to test. |
| Evaluation criterion | A test can exercise a decision without starting a real process. |
| Warning | Starting a process inside the decision function can force every test of that branch to run the process. |
| Method | Represent the requested operation as data. Return it to a caller that performs the operation and feeds its result back into the logic as another input. |
| Example | A review coordinator returns a request to launch a worker. Feed it a launch failure in a test and examine whether it schedules a second attempt. |

The criterion can help someone reject a design while still leaving them
unable to construct a better one. The method gives them a design to try.
The example shows where to look for evidence that it worked.

### Match the help to the task

| Kind of work | What makes guidance actionable | Example |
| --- | --- | --- |
| Mechanical operation | Show how to perform it and interpret the result. | Check that you edited the source. Regeneration overwrites edits to published pages. Run `{{command}} generate` and inspect the published passage. If a fragment is missing, trace where the page includes it. Declaring a fragment alone leaves it unused. |
| Investigation | Identify where to look and which observations distinguish explanations. | If a worker missed a rule, compare its actual brief with the published role. A rule absent from the brief could have been lost during delivery. |
| Judgement | Explain which considerations matter and when they change the conclusion. | A precision change can be harmless for display yet alter a decision if the rounded value is compared with a threshold. Trace which value the comparison uses. |
| Creative design | Give a way to generate alternatives and explore their consequences. | Move the decision about retrying a failed operation from the worker to its caller. Which one can tell whether repeating the operation would duplicate an effect? |

An experienced developer may already know how to trace callers. They
may have no way to guess which measurement is authoritative here. Give
them that project knowledge or a route to it, including enough context
to recognise when they need it.

%% See `design@methodology@teaching-a-method`.
### Would an example help here?

Read the explanation without the example. Where would the intended
reader still struggle to recognise a distinction or apply an unfamiliar
technique? Show the part they would have to invent. If they can
already act confidently for the right reasons, leave the example out.

Try varying the case while drafting.

- Keep the situation looking much the same. Change one condition that
  should lead to a different decision. Can the reader tell what matters?
- Change the setting but keep the same reason for acting. Would the
  reader recognise it elsewhere?

Often the comparison reveals a condition worth stating directly.
Publish both cases only when seeing the difference helps. If you
return to an earlier example, check what the reader must remember.
A change of premise can make two sound recommendations look
inconsistent. Give the relevant premise where it matters or keep
the explanation together.

%% See `design@knowledge@presentation-and-meaning`.
%% See `design@knowledge@preserving-understanding`. A failed trial alone cannot tell the author which side to change.
### What if the example fails?

Try the example from the reader's starting point. If it fails, recover
what the reader needs to accomplish and what the project promised.
Check whether users were told they could rely on the example itself.

| What you find | How to respond |
| --- | --- |
| An existing route serves the reader. | Try that route and correct the example. |
| A promised capability fails. | Investigate the defect. A workaround in the instructions can still leave the promise broken. |
| Meeting the need would require a new capability. | Bring the opportunity to [design](handbook:methods/design.md) before extending the product. |
| The reader can apply the lesson without the example. | Consider removing it. |

## Which instructions belong together?

If two directions seem related, try a case where only one applies. Would
a reader looking for the second skip it because the first concerns a
different task?

For example, an author may need an owner ruling on a conflict. Someone
preparing a review needs to know what to give the reviewer even if there
was no conflict. Give each occasion a separate place. Put the review
directions in the review method and point to them from here.

Try the converse when a reader has to consult several passages to act.
Bring a term's definition to its first use. Put a qualification beside
the action it limits. If someone must save a worker's output before
releasing its checkout, teach those actions together in that order.
A warning first encountered after release comes too late.

{{fragment:presentation}}

### What answer does the form invite?

Try a table, template or questionnaire on the case where one question
fits least well. Could a careful contributor invent a rule just to fill
a gap?

For example, “When does it leave the record?” makes sense for a plan
or an issue. Applied to a goal, it invites the answer “when achieved”.
Achieving a goal can be the beginning of a long obligation to maintain
the result.

If readers need to know when to reconsider each kind of knowledge,
ask that question instead. If only some items have a retirement rule,
explain it with those items or leave room for an inapplicable answer.

### How far does a condition reach?

{{fragment:condition}}

%% See `habit@agents@loses-conditions-in-a-rewrite`.
## When you change or remove an instruction

You know the old text, so you will not notice what the new one lacks. Its reader
will not notice either. Look for what the passage did before you
change, shorten, move, reorder or remove it.

%% A large change is an occasion that the editor notices. See `design@methodology@methods-gathered-by-subject`.
When you add much to a page or change much of what it says, look at the whole page too. Additions scatter a subject over several places.
Read [the signs](handbook:references/gather-by-subject.md#does-the-page-need-it) and compare the page with them. The same page says how to put
it in order. Tell the owner if you see the signs. Whether to do it now is a separate decision.

%% See `design@knowledge@value-of-guidance` and `design@methodology@instruction-admission`.
### What would the reader lose without this passage?

This helps where the choice is difficult. It requires no written assessment of each passage.
Try reading what the intended reader receives with the passage removed.
Compare each affected route. A second copy in your project introduction
can hide a loss for workers who receive only a brief or for projects
without that addition. A different action is one possible consequence.
Here are other contributions to look for.

| Contribution | What the passage can give the reader |
| --- | --- |
| Knowledge | Where the project stores its operating assumptions |
| Recognition | Signs that a small repair reopens a design question |
| Understanding | Why an independent reviewer should first form their own judgement |
| Judgement | Which consequences make a mutation test worth running |
| Capability | How to construct a test oracle independent of the implementation |
| Orientation | Which method can help and where to find it |
| Interpretation | An example distinguishing two similar kinds of knowledge |
| Coordination | What another participant needs before starting work |

Read a list without its introductory sentence. Can you still tell
who should take the actions and when?

Consider the effort involved too. Two people can arrive at the same
answer even though one spent an hour rediscovering what the other
could read in a paragraph.

%% See `design@methodology@observed-habits`.
### Did it hold a habit back?

Before you remove an instruction, read the
[habits of agents](handbook:references/habits.md) and ask whether it held one of them back. If you find none, say so and judge the removal on its merits.

%% See `design@knowledge@learning-from-our-own-use`.
### Does it still reach its reader after a move?

When moving instructions, trace both routes from the same starting
point. A worker may receive its brief without the method that dispatched
it. Moving a responsibility from the brief into that method can make it
disappear for the person who needs to fulfil it.

### What survives an edit?

%% See `design@knowledge@experience-into-guidance`.
Before replacing a procedure, recover what it helped someone do.
A step can carry several things at once.

| What might disappear? | How to check the replacement |
| --- | --- |
| A responsibility | Can the reader tell what they still owe, even if they choose a different technique? |
| A way of reasoning | Try an unfamiliar case. What would help the reader recognise the risk and choose a response? |
| Knowledge of a capability | Start with the problem alone. Would the reader discover the tool in time to use it? |

For example, retiring a sequence of Git commands can also remove the
only warning that two sessions editing the same checkout can commit
each other's work. Try starting a second session. Does the new method
still explain how both can work concurrently?

Some problems disappear with the procedure. Decide which needs remain
and where readers will meet them. If readers would owe less than the owner agreed to, ask the owner.
Explain a deliberate change in what readers owe in the design account.

%% See `design@knowledge@learning-from-our-own-use`.
%% See `design@knowledge@experience-into-guidance`.
When retiring a requirement, look at examples a newcomer is likely
to copy. Could they still suggest that the old procedure is expected?
Explain which part remains useful where the reader makes that choice.

When editing a permission, try a case just inside its original
limits and another just outside. Compare both editions. What could
someone now do without asking that used to need approval? What
could they previously decide for themselves that they now have
to bring back? Check that whoever can grant that authority intended
each change.

Read a shortened passage without the original. Can a reader still
recognise the occasion, apply the exceptions and understand why the
order matters? Restore the lead that identifies who needs a list or
the example that makes a distinction usable, even if neither adds
another action.

%% See `design@methodology@instruction-rationale`. Keep the case where the phrase survives but loses its effect.
### What could a later editor remove by mistake?

An instruction can be easy to delete precisely because it has been
working. Nobody encounters the problem it prevents. Give the next
editor a reason to recognise it before shortening or moving the text.

In the editable [handbook source](handbook:references/handbook.md),
use a maintenance comment beside the wording. Point to the design
that explains the problem. Add the local reason when it would be
easy to miss. One comment can cover a section if its scope is clear.

For example, suppose a project wants contributors to investigate a
repair even when a reviewer suggested it. Replace `<component>` and
`<subject>` with the component anchor and design subject identifier.

```markdown
%% Keep the review case explicit. Finding a defect can make its
%% remedy look settled. See `design@<component>@<subject>`.
Investigate before making a change, including repairs during review.
```

Outside the example fence in Markdown source, the two lines
beginning with `%%` are maintenance comments. The generator removes
them, leaving the instruction. Keep any explanation needed to apply
the instruction in the chapter itself.

When several passages apply the same design, leave a pointer from
each. When that design changes, give its citation to `{{command}} show`.
Follow the incoming references and try the original situation against
each affected passage. A reviewer may receive a role alone while
the author reads a full chapter.

In the example, would someone acting on a review finding still
recognise the need to investigate? Imagine adding “Skip investigation
when a reviewer has already suggested a fix.” The original sentence
could remain exactly where it was and still lose its effect.

A test pinning the sentence would miss that conflict and reject a
clearer rewrite. An editor can change the expected words as easily
as the instruction. Test mechanical promises such as whether an
addition reaches the intended role. Judge what the reader can
understand and do from the resulting text.

If an explanation is hard to structure or its uncertainty could be misread,
[working prose](handbook:references/prose.md) helps.
