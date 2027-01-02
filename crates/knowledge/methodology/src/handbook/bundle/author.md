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

%% See `design@methodology@readers-are-told-what-binds`.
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

%% See `design@knowledge@value-of-guidance` and `design@methodology@teach-what-an-agent-would-not-think-of`.
## What would help the reader?

Start with a situation the reader faces. What could they recognise,
understand, decide or accomplish with help? What would they otherwise
have to establish again? You can offer a useful technique before anyone
has failed for lack of it.

%% See `design@methodology@teach-what-an-agent-would-not-think-of`.
**Ask whether an agent would think of it, and not only whether it knows it.** An agent knows most techniques and most
kinds of question. It seems to raise few that nothing in its context points to, and nobody notices what it left out.

| Does it know? | Would it think of it here? | What helps |
| --- | --- | --- |
| No | No | The fact, or how to do it, where the choice is made |
| Yes | No | A short prompt where the choice is made, without explaining the technique |
| Yes | Yes | Nothing |

You have the subject in mind, so it looks obvious to you. Give a case to a fresh agent without the passage, or look in transcripts at what agents
did there. Keep prompts few. Each takes attention from the others, and a reader can work through a long list and look for nothing else.

These questions help with proposals, repairs and decisions about what
to keep. Use them where the choice is difficult. They require no
written assessment of each passage.

| Question | What to examine |
| --- | --- |
| Need | The situation, and what would improve for the reader |
| Contribution | What the passage adds to everything the reader already receives |
| Delivery | Who needs it, and when. Offer a detailed procedure where its task arises, if someone who faces the problem would recognise when to look for it. |
| Work | What following it costs each time. Could readers choose the technique when it helps? |
| Expression | Whether fewer words say it more clearly. Read the shorter version alone. Can you still tell which action follows under each condition? |

Something worth preserving can belong elsewhere. That an upstream issue is still open goes stale in the project introduction. The
design subject can say what the workaround is for and when it can go, and the code can point there.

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
the alternatives. Look first for something to merge or remove. Compare new text with simplifying the work,
improving a tool or leaving the matter to judgement.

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

%% See `design@methodology@quality-of-a-method-is-judged-in-real-work`.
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
mutation for every edit can make someone invent a fault for an edit that only
adds a line to a list. Each step in the procedure can have a
clear purpose while the procedure as a whole wastes effort.

Weigh existing and proposed instructions alike. The more work they
impose, the more often they reach readers and the more alternatives
they rule out, the stronger the case for them needs to be.

%% See `design@knowledge@value-of-guidance`.
A short instruction can impose hours of work, and a detailed explanation can save every new reader a search.

Try shortening last. A reader who misses a qualification may have
no reason to look for the longer explanation. Remove what is obsolete only once you know what still depends on it. Keep separate steps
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
**If a reader does a step worse without a reference, tell them to read it, when, and what it gives.** Agents pass over “see”. Name an event that they notice and that seldom comes for nothing, or they ignore it.
Where they need no page, a link is a citation. Leave it, and invent no event for it.

For a project addition, read the assembled method. An addition comes
at the end. If it changes an earlier choice, give readers a reason to
consult it before they act, for example in the project introduction.

## How will this method work alongside others?

%% See `design@knowledge@methods-together`. The two moments are deliberate. An author often sees only afterwards how much a page has changed, per `design@methodology@what-a-method-keeps`.
Ask these questions before you write a new method or role, and once a large change of a page is drafted.

- **Would someone who is busy with another activity notice that they need this?** Describe the occasion where they are then.
  Someone who repairs a defect found in review can be the first to meet the problem that your method addresses.
- **What does it need from another method, and what does another method need from it?** Name that result, and say what can go on without it.
  Say what would send the reader back. Let one activity wait for another only where starting early would do harm, as when work is merged before
  its review. A trial can overturn a design that looked finished.
- **Does each page keep the part that answers its own reader's question?** One idea can serve several choices, and each needs its own teaching.

Before you write a new method, read [how one method works with others](handbook:references/handbook.md#write-a-method-that-works-with-others). It follows a method
through design, investigation and testing, and one case through two chapters.

%% See `design@methodology@no-handbook-page-over-40000-bytes`.
### What should a reader get from one chapter?

Try a case with the published instructions, including project additions.

| Question | Where to help |
| --- | --- |
| Would someone recognise the need to think about this? | Describe the occasion in AGENTS.md or the method that raises the question. |
| Can they handle an ordinary case correctly? | Keep the reasoning and qualifications needed for that decision in the method. |
| Can they handle a difficult or specialised case? | Name the difficulty, and tell them to read the reference when they meet it. |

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
| A responsibility arises well after the first reading | Give a cue when it matters. For example, before retiring a plan, correct its account of what was settled and look for knowledge still confined to it. When you put a question off, check that whoever has to answer will still have a real chance to decide it. |

A partial summary can look complete. If readers need another passage
to decide, tell them when to consult it and what to look for there.
Check that they can reach it from where they work. A reviewer asked
to read a method as evidence of the project standard still needs the
role to explain how to assess the work.

%% See `design@methodology@what-a-specialist-reviewer-looks-for`.
## What could a new reviewer establish?

Before you add a role, ask what this reader could find that nobody else would. Could an existing
reader do it? A role of its own helps when it needs another starting point or particular expertise.

%% See `design@methodology@levels-in-a-reviewer-role`.
**Give each level a heading of its own**, so that the reader sees what weighs how much.

| Level | What it holds in a reviewer's role |
| --- | --- |
| Essential | How to conduct a review, such as to start fresh, examine the work itself, look further than the list and say what was not examined |
| Plain | The order of reading, and a short list of checks. Each is **a likely mistake that you can name beforehand**, with something to look at. It gets a line in the report, since nobody would otherwise see that it was skipped. |
| Guidance | Where to look for what nobody could anticipate. It asks for no line. |

Ask for a judgement of the result and not of how the author worked, except for what binds. Let the reader report a problem without a remedy. Otherwise they could
keep back a conflict that they cannot resolve. Before you write a role, read [its outline](handbook:references/handbook.md#write-a-role-for-a-reviewer).

%% See `design@methodology@readers-are-told-what-binds`.
## What must the reader do?

Imagine someone choosing a different way to achieve the purpose. What
would be lost? If the project cannot do without the action itself, or without its result, make that an essential
responsibility and explain why. For example, a second reader can challenge an assumption the author
never thought to question, so independent scrutiny is essential. Which command launches that reader remains a choice.
If a project needs particular expertise for some work, name that work and say why.

Group a method's essential responsibilities under a heading of their own.
A project addition can give its own requirements a separate heading where
it appears. If it replaces a suggested technique, say when the local
approach applies and what it still has to accomplish.

%% See `design@knowledge@how-much-authority-to-give-an-instruction` for the three levels, and `habit@agents@treats-advice-as-optional`. “What will agents do with a firm rule?” holds the opposite failure, so change them together.
### Which authority does the instruction need?

**Give each instruction the authority it needs, and no more.** Ask first whether the process itself matters, or only its result. A reader who did not write the work sees what its author
cannot, and a good result does not show that anyone looked. So the review itself matters. How an author came to a clear explanation does not.

| Level | What it is for | What happens when someone does not follow it |
| --- | --- | --- |
| Essential responsibility | A process that matters in itself, or a result that the project cannot do without. Require only that part, and leave the way to do it to the other levels. | Only the owner can accept it. The agent reports what stands in the way. |
| Plain instruction | The way that is clearly better in nearly every case | Nothing critical. The work can be a little worse, and a review of the result or later work can repair it. |
| Guidance | Approaches, questions and examples that do not fit every task | Nothing. The agent chooses how to use them. |

How to decide, to argue or to record a design can take many shapes. Teach it mostly as guidance.

**Ask of a new instruction whether guidance would do, and look for an argument before you give it more.** If everything is an absolute order, each addition has to be fitted
around the others, and a minor instruction weighs as much as a vital one. An argument for a plain instruction can be that agents leave the step out, since they tend to skip what is worded as
advice. Ask two questions. What is lost if every agent skips it? Would it be right nearly every time?

| Answer | How to write it | Example |
| --- | --- | --- |
| The project cannot do without it, whatever the task. Or a mistake cannot be undone, the choice is the owner's, or one exception would harm the others. | Under a heading for essential responsibilities, or with the words that it is mandatory or that only the owner can allow it. A bare imperative looks like a plain instruction. Say what is enough. | You must ask the owner before you publish. Only they can allow it. |
| Something is lost, and it is right nearly every time | A plain instruction in the imperative, where the choice is made. Say what is enough. Leave it bare, unless [it needs its reason](#when-does-an-order-need-its-reason). Other reasons go into a comment of the source. | Save the output of a failure before you try again. |
| Something is lost, and the case decides | Guidance that says that the choice is theirs, and names what decides it | Decide whether a second reader should derive the answer independently. It pays when nobody would notice an error. |
| Nothing is lost | Guidance in a few words that says when it helps, or no sentence at all | If you keep working during a review, a slot of the worktree pool holds the revision still. |

Where a lapse would be costly and the result would not show it, do not rely on the wording alone. Let a second reader look too, or a tool show it. That alone does not make the step essential, or most steps would become so.

%% Drafts of ours kept getting an order that was wrong for some cases, per `design@methodology@what-a-method-keeps`.
**When you write a plain instruction, look for a case where it would be wrong, and write its limit.** Try an unusual reader
and an ordinary case that it would forbid. If it was advice before, that may be why, so look for the reason, for example in a comment of the source.

Strictness where the case decides does more harm than a skipped piece of advice.

Read your draft for "consider", "try", "you can" and "see", and ask both questions there. Many of them can stay.

%% See `design@methodology@most-orders-go-without-a-reason`, `habit@agents@skips-a-costly-step` and `habit@agents@treats-advice-as-optional`.
### When does an order need its reason?

Leave most orders bare, since a reason that is longer than the step hides it. Give the reason in a sentence, in the text that the agent receives, where it would otherwise decide against the order or misapply it.
This holds for an essential responsibility too.

| The order | What goes wrong without a reason | What the reason says |
| --- | --- | --- |
| Asks for much more work or time | The agent wants to finish. It sees the cost now, and no benefit. | What it cannot see from where it stands, and who pays for that later |
| Questions something the agent believes, such as its own conclusion or that this change is too small to need the step | It is sure, so the step looks pointless. | Why it looks right to the agent and can still be wrong |
| Could be taken further than you mean | It knows only the form of the order. | What the order is for |

For example, someone who has just searched for every caller sees no need for a second search. "Have someone independent look for other users" gets skipped. "However carefully you read the files you selected, you do not see a user in the others" tells them why their own
search does not settle it.

- **Try to make the step cheaper first.** Ask for it once, ask for less, or give it to a tool.
- **Give the reason you really have, and in general terms.** "This improves the quality" persuades nobody. If you find no reason, do not invent one. Question the order.
- **Leave out the story of what once went wrong.** Its context is missing, so the reader wonders what it is about and cannot tell whether it says anything about their case. Say why it goes wrong, and keep the story in the record, where [such experience belongs](handbook:methods/record.md#keep-what-you-learned-on-the-way), or in a comment of the source.
- **Do not add one because an agent might think any step needless.** Small changes have to have done the harm that the step prevents.
- **Still say what is enough.** Otherwise the agent can answer that the reason does not reach its case.
- **Do not count on the reason alone.** Whoever read the order hours ago may not think of it when the moment comes. Put it where the action happens, and where a lapse is costly let a second reader look.

%% See `design@knowledge@how-much-authority-to-give-an-instruction` and `habit@agents@applies-a-rule-too-far`.
### What will agents do with a firm rule?

They follow it, and may also apply it where you never meant it to go.
They know the words of the rule and not where it was meant to stop. If a rule says that every change is reviewed, the repair
of a finding is a change too, and so is the repair of that repair. Nothing in the rule says when it is enough.

Teaching a method often serves better. Explain what it achieves, when it
helps and where it stops helping. The reader can then handle the case
you did not think of. An essential responsibility tends to earn its place in cases like these.

| Why require it | Example |
| --- | --- |
| The result must never be missing. | Someone independent examines the work before integration. |
| A mistake cannot be undone. | Ask before publishing a version. |
| One exception would harm the others. | Each task has its own worktree. |
| The choice belongs to the owner. | Ask before adding a paid service. |

Agents have other habits that can turn an instruction against its purpose.
Before you settle the wording, read [What agents tend to do](handbook:references/habits.md) and try it
on those that could meet it. They matter too
[when you remove an instruction](#did-it-hold-a-habit-back).

When you do write a rule that could be taken too far, say what it is for, what is enough and what stays open. If you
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

%% See `design@methodology@teaching-a-method`. The construction is the point of the example.
## How can the reader reach the result?

Start with a case the reader will face. What might they still have to invent before they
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

With the criterion alone, someone can reject a design and still be unable to build a better one. The method gives them one to try.

### Match the help to the task

| Kind of work | What makes guidance actionable |
| --- | --- |
| Mechanical operation | How to perform it and how to read the result. For example, a passage can be declared and still be missing from the published page, so say where to look for it. |
| Investigation | Where to look, and which observations tell the explanations apart |
| Judgement | What matters, and when it changes the conclusion |
| Creative design | A way to generate alternatives and to explore their consequences |

An experienced developer may already know how to trace callers. They
may have no way to guess which measurement is authoritative here. Give
them that project knowledge or a route to it, including enough context
to recognise when they need it.

%% See `design@methodology@teaching-a-method`.
### Would an example help here?

**Use an example only where a capable reader of the general sentence could make the mistake without noticing, or knows what the
sentence asks for and could not see how to do it.** Show that part. Otherwise state the condition that decides, and leave the
example out.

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
| The reader can apply the lesson without the example. | Remove it. |

## Which instructions belong together?

If two directions seem related, try a case where only one applies. Would
a reader looking for the second skip it because the first concerns a
different task? Then give each occasion a place of its own.

Try the converse when a reader has to consult several passages to act.
Bring a term's definition to its first use. Put a qualification beside
the action it limits. If someone must save a worker's output before
releasing its checkout, teach those actions together in that order.
A warning first encountered after release comes too late.

{{fragment:presentation}}

Number steps only where another order goes wrong. Otherwise describe the tools and what the result must be.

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
A page can also become something else through several small edits. Compare it with its title, its opening and its line in the list of AGENTS.md. If they no longer
fit, or the change is large, ask [how it works alongside the others](#how-will-this-method-work-alongside-others).

%% See `design@knowledge@value-of-guidance` and `design@methodology@teach-what-an-agent-would-not-think-of`.
### What would the reader lose without this passage?

This helps where the choice is difficult. It requires no written assessment of each passage.
Try reading what the intended reader receives with the passage removed.
Compare each affected route. A second copy in your project introduction
can hide a loss for workers who receive only a brief or for projects
without that addition. A passage can give more than an action. It can tell where something is kept, how to recognise an occasion, why something is
done or which consequences decide. [What survives an edit](#what-survives-an-edit) says how to check the rest.

%% Reviewers kept finding something that still relied on an example that had gone, per `design@methodology@what-a-method-keeps`.
**When you remove an example or a table, find what still relies on it.** Open the designs cited beside it, search the project for its
words with `{{command}} search`, and read what remains on the page. A later sentence can still speak of it.

Read a list without its introductory sentence. Can you still tell
who should take the actions and when?

Consider the effort involved too. Two people can arrive at the same
answer even though one spent an hour rediscovering what the other
could read in a paragraph.

%% See `design@methodology@safeguards-lost-when-the-instructions-were-relaxed`.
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
| Recognition | Start with an ordinary task. Would the reader still see that this is the occasion? |
| A fact or a reason | Could the reader still say where to look, or why not to take the obvious way? |

For example, retiring a sequence of Git commands can also remove the
only warning that two sessions editing the same checkout can commit
each other's work. Try starting a second session. Does the new method
still explain how both can work concurrently?

Some problems disappear with the procedure. Decide which needs remain
and where readers will meet them. If readers would owe less than the owner agreed to, ask the owner.
If they owe less on purpose, say in the design why what they still owe is enough, and in the commit message what changed.

%% See `design@knowledge@learning-from-our-own-use`.
%% See `design@knowledge@experience-into-guidance`.
%% See `design@methodology@old-examples-keep-teaching-a-retired-rule`.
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
leave a maintenance comment beside the wording. Begin each of its lines with `%%`, and the generator removes them.
Point to the design that explains the problem, and add the local reason when it would be
easy to miss. Say why the passage is there, and [not what it replaced](handbook:methods/record.md#explain-why-it-is-this-way-now). One comment can cover a section if its scope is clear.
Keep any explanation needed to apply the instruction in the text itself.

When several passages apply the same design, leave a pointer from
each. When that design changes, give its citation to `{{command}} show`.
Follow the incoming references and try the original situation against
each affected passage. A reviewer may receive a role alone while
the author reads a full chapter.

A sentence can stay where it was and lose its effect. “Investigate before making a change, including repairs during review” still
stands after someone adds “Skip investigation when a reviewer has already suggested a fix” elsewhere, and nobody follows it.

A test pinning the sentence would miss that conflict and reject a
clearer rewrite. An editor can change the expected words as easily
as the instruction. Test mechanical promises such as whether an
addition reaches the intended role. Judge what the reader can
understand and do from the resulting text.

If an explanation is hard to structure or its uncertainty could be misread,
read [working prose](handbook:references/prose.md).
