# What a design rests on

What counts as a ground for a design, what the words of the owner add to it, and what an earlier approval weighs when a better design turns up.

## What may a design rest on? `subject:designs-rest-on-argument`

An agent asks whether a proposal looks right, and the owner says yes. The
design then says "the owner agreed". The next agent takes that for a decision that only the owner can undo,
and stops asking whether the solution is any good. Designs resting on approvals "became a critical defect in the past", in the
owner's words.

### Facts and arguments, never agreement

A design holds as long as its argument does, whoever brought it, per `goal@designs-decided-on-facts-and-reasoning`. In the owner's description of 0.12, "I could only bring facts
from outside (which are usually valid arguments to defend a shape above another) or a choice at a fork".

An owner approves on the strength of what the agent showed them. If the design then cites the approval, the
agent's own argument comes back looking like independent support. The approval still matters, since it lets the work go
ahead. The commit message and the plan are where that is told.

A lasting requirement becomes a goal, where the owner sees it in their own words and
can change it. It binds before that too. Some are too narrow for a goal, or the owner declines one, as they did for the oldest
Git version we support. Those stay in the design as theirs. `issue@methodology@owner-knowledge-without-a-good-home` collects such cases.

Between ways that would all do, the design says just that, and needs nobody's preference. It is tempting to protect such a choice, as the owner's or with a rule that it changes only for something new, so that sessions do not flip it back and forth. Release 0.12 had such a rule, because of a doubt and without a recorded case. We have none, for these reasons.

- In the owner's experience the case is fairly rare, and two ways often look equal only because some argument has not been raised yet. A guard could hold it back. So Design and Discuss ask to look for it once more.
- If both ways do, a flip costs a rebuild and makes nothing worse. The owner is certain that in practice nobody rebuilds one way into the other without an argument for what that gains. An agent can always produce an argument, as `goal@designs-decided-on-facts-and-reasoning` warns. A guard would not stop that, since it asks for a new argument too.

No longer recording who picked has a cost. A taste that returns, such as one for short names, may be asked for again, per `issue@methodology@owner-knowledge-without-a-good-home`.

We know of no choice that went back and forth, and that is weak evidence. On 2 January 2027 we searched for words that describe such a reversal, and a silent one leaves none. The guard was also in force from October 2026 at the latest. A flip that costs something would be a reason to look at this again.

Two things look like such a choice and are not.

- **A weight between two costs.** An owner who accepts lost speed to keep every reading gives an argument, and it is recorded.
- **A choice against the agent's advice, or between ways with different costs where the agent recommended none.** Something was weighed there, even if the owner could not say what decided it. It holds until something new speaks against it, or a later agent would quietly undo what the owner decided. A yes to the agent's recommendation is not one of these. Nearly every yes picks between ways that differ, so agents would otherwise credit the owner with their own ideas.

This leaves the owner's authority where it was. They set the goals, reserve choices, and say what to do and what to leave alone. These
settle who decides and what happens. They do not tell a later reader why a design is good. What the owner tells agents about users and priorities is still worth
recording, per `design@methodology@autonomy-builds-on-recorded-answers`.

### When a new argument speaks against the owner's choice

Bringing each one to the owner would freeze the record around small choices. Never telling them
could undo something they care about. So the agent asks first if users would notice or the change is costly to undo, and
otherwise makes the change and reports it. This is about choices and approvals. An instruction, a requirement or a reserved
choice stays until the owner lifts it. Our first wording left that out, and a reader found that it let an agent
override "don't touch that file".

### Why a test on the sentence

Release 0.13 explained the difference between an approval and an "explicit ruling", which settled a choice. Agents
then had to judge which of the owner's sentences were rulings. We suspect that this invites the mistake, and cannot prove it. On 25 December 2026 the
owner said "That looks right for the behaviours". The agent answered as if that settled the matter, then applied it to a consequence it had
not told them about.

The same day we read eleven passages of our designs that said the owner had agreed or chosen. Most had a reason beside it. A few had
nothing else. The owner had the impression that this happens more often than under 0.12. Our designs named them with a verb of agreeing, choosing
or ruling 3.9 times in 10,000 words then, and 5.9 times before we went through them. That agrees with the impression. It does not tell which passages had a
reason, and most of the record was rewritten in between.

We then went through about a hundred passages. Most had a reason, for some we found it in the history, and a few had none. The pass
also did harm. It removed about a dozen instructions, refusals and permissions of the owner, such as the permission to merge without Windows and the refusal to
let `init` write a CI workflow. The record had
named them only as the owner's words, which was what the pass was taking out. A reviewer reported several of them before the merge. The session
restored some and overlooked others, that permission among them. Readers of the whole commit found the rest later. So whoever repeats such a pass should
list what the owner instructed, refused, allowed or asked for before editing, and compare the list with the result. Give each point of a review an answer
before merging.

The test on the sentence is easy to apply. It still leaves a judgement, since someone who has just heard "yes" can write that the owner
"preferred" a way. A yes to the agent's own recommendation is no choice of theirs. To credit them with one does lasting harm where the record protects it from change, as it does for a choice against advice. On 26 December 2026 a session in another project,
which had the table, credited the owner with its own proposal. The reviewer of the record caught it. Others credited a reason to the owner that was the agent's own. The owner finds this fairly common, also in the past, and expects that it can pollute a
record over time. So the reviewers of the record and of the exchange both have it among their fixed checks.

### The rule of 0.12 also did harm

It asked for an argument, a rival and a cost for each decision. Agents who had none made them up, see
`design@knowledge@rules-that-work-against-their-purpose`. That is why "we do not know why" is a good answer here, and "nobody weighed this" where we know it. An invented reason
hides better than "the owner agreed", so a search for this defect has to look for those too.

### Why does every agent learn on arrival to tell a proposal from an approval?

An owner can ask for advice on an idea they already favour. If the
agent takes agreement as an instruction to defend the idea, it may
never investigate the premise most likely to change the answer.
The owner can act on that advice even if the agent changes no files.
A reviewer can make the same mistake on encountering an approval
in a saved exchange.

Give the main session and workers the distinction between a proposal, an
approval and the other kinds before they choose a method. The question
that elicited a short answer often establishes its scope.
See `goal@design-with-agents-as-counterparts`.

One of the kinds is a fact that the owner states. Version 0.12 asked agents to verify the owner's word, and the advice was lost
in two moves without a decision to drop it. An owner can remember wrongly like anyone else, and once recorded, their remark becomes a premise that nobody revisits. What only
they can know, such as who their users are, is taken as their report.

## When should the record quote the owner? `subject:quoting-the-owner`

Record asks for a quotation where the exact words matter, and leaves the rest to the author. Both ways of writing down what an owner said go wrong.

### A paraphrase loses what was meant

"I think" and "likely" disappear, and a remark becomes a requirement. Reviewers found this in three projects, per `habit@agents@drops-the-owners-hedges`. The new sentence reads well, so only someone who compares
it with the exchange can tell. A quotation keeps the doubt without anybody having to think of it.

### A quotation can weigh too much

Words in quotation marks look like a rule, also when they were said in passing, and they do not show that the owner has changed their mind since. The owner has the impression that agents give their words more weight
when they are quoted. We looked for a case in the record and found none. Three things work against it and leave quotations possible. The question stays with the answer, both reviewers check what is attributed
to the owner, and nothing in an issue settles a question.

### Forbidding quotations looks attractive

Up to 0.12 no design or commit message could quote the owner, and an issue only where they asked for it. Two grounds supported it. The owner had found quotations of little value most of the time, as long as the attribution was right, and thought, with some
doubt, that they were out of place in designs. And two sessions had changed quoted words to get them past the checker. The second has nearly gone, since the checks on identifiers leave text in quotation marks alone, per `design@check@quotation-read-by-no-id-lint`. Only a complete citation in backticks is still resolved there. If it names nothing any more, take the backticks away and leave the words. The record of that choice named quotations as the way to return to
if misstated attributions came back, and they did. Quotations go wrong too. Of at least 24 wrong attributions in one set of reports, five were quotations, per `grounding@methodology@misattributed-owner-words-and-conflicting-rules`.

- `relies-on` `habit@agents@drops-the-owners-hedges`

## What weight does an earlier approval have? `subject:earlier-approval-gives-a-design-no-weight`

### That it was approved is no reason to keep a design

The owner has seen agents count reversing a recorded choice as a cost
in itself, especially during implementation. A better alternative can
then disappear before anyone discusses it. An explicit promise to a
user or a reason discovered in use deserves weight even if the earlier
approval adds none.

Compare the designs under the same conditions first. Then ask what
a transition would disrupt and when it would be worth undertaking.
Even a large documentation rewrite can be staged. If the work must
wait, preserve the opportunity and the circumstances that would make
it worth pursuing. Otherwise the cost of updating the record can
keep the project committed to the solution it happened to record.

This gives nobody leave to reverse a choice in silence. Where the owner chose against our advice or between ways that differ, the choice holds until something new
speaks against it. `design@methodology@designs-rest-on-argument` says this, and when to ask the owner first.

### A better design can be recorded before it is built

If the owner and the agent do settle on the better design, the agreement
can enter the record before anyone has time to build it. Someone
designing a neighbouring operation can then follow it, provided the
account says what callers get today. See
`design@knowledge@design-ahead-of-implementation`. A promising
alternative that nobody has agreed to still needs to look like one.
