# Design discussion with the owner

## Decide which choices to discuss `subject:which-choices-the-owner-takes-part-in`

### How can approval leave the owner out?

While redesigning reviewer instructions here, the agent offered four
short choices. The owner accepted all four and immediately pointed out
that no discussion had taken place. The answers expressed preferences.
They gave the owner little chance to examine the assumptions, change
the comparison or discover what the design would mean in use.

Distinguish authority, participation, visibility and discretion. An
owner can delegate authority and still value understanding the design
through working on it. A later account makes a decision visible but
cannot restore that opportunity. Requiring a ruling on routine details
would consume the time that makes participation in consequential
choices possible. See `goal@owner-participation-in-design` and
`goal@extensive-agent-assistance`.

### What makes a choice worth developing together?

Nearly every repair can be traced to a project goal. Asking whether
the goal is relevant would bring routine repairs to the owner. Ask
instead what would change in the owner's account of how the project
achieves that goal. A change to the algorithm behind a scientific
result can leave the public interface untouched while changing the
basis for trusting the result. A new diagnostic can affect every
caller while leaving the underlying approach intact.

The owner may want to help shape the first choice even after giving
an agent authority to decide. For the second, an explanation of the
effect on callers can be enough. Investigation helps establish the
consequences. The number of credible solutions left after investigation
says little about how important participation is.

### Which part of the choice belongs to the owner?

Distinguish a fact the agent can investigate, a choice the owner
reserved and an opportunity for participation. Reviewers in thaum
found a question that asked the owner to choose between a behaviour
the text required and one it forbade. Explain a conflict and ask about
reopening the commitment if there is reason to change it.

Delegation of a design choice does not by itself authorize an irreversible
act. An approval of an agent recommendation supplies neither additional
grounds nor a permanent reservation. Preserve the reason, the scope
and any express limits so a future session can challenge the choice
without casually reversing it on the next change of perspective.

What an agent does while the owner has not answered is in `design@methodology@an-unanswered-agent-asks-again-and-may-go-on`.

## What does an agent do without an answer? `subject:an-unanswered-agent-asks-again-and-may-go-on`

### How far its discretion reaches

An agent settles a choice without an answer only where that choice is its own. How far that discretion reaches was asked on 17 December 2026. Of three positions the owner "was aiming for" the middle one "overall", which covers
technical design choices within established intentions and acceptable consequences. They did not take the widest, any choice that they have not explicitly reserved, nor the narrowest, local choices that are cheap to undo.
They added that "such decisions reach me at some moment". So that a choice was not reserved does not alone make it the agent's.

### Ask once more, and go on with what may go on

An unanswered proposal leaves the owner's position open. Attributing
it to the owner could turn an ordinary exercise of discretion into a
constraint on later work. Waiting for an answer on every proposal
would surrender the discretion the owner delegated. So for a choice that matters
and lies within the agent's discretion, the agent asks once more and goes on meanwhile, and its report says that the owner has not answered.
The owner may then find it already built and merged. Where merging would reach users at once or be costly to undo, the agent builds it and holds the merge. A finished branch
can then wait while the owner is away, which costs less than undoing the merge.
What an open discussion is about waits altogether, and so does a consequential choice met while working alone, per `design@methodology@nothing-is-built-while-a-discussion-is-open`. Elsewhere a wait would teach agents not to ask, as `design@knowledge-architect@owner-reservations` explains. In a discussion that danger is small, since the owner sees when none was opened. So an agent
has to find out who can decide, and say on which grounds it went on.

## Does a wrong premise undo an agreement? `subject:a-wrong-premise-does-not-always-undo-an-agreement`

### The choice can be open again

A false premise discovered during implementation can undermine an
approval. Pause the work that depends on it and look at the choice again.
`design@methodology@designs-rest-on-argument` says when the owner has to be asked first and when the agent
makes the change and reports it. Timing alone changes neither discretion nor authority.

When the choice has to be reopened with the owner, the work that depends
on it waits. They had weighed it, and going on would undo what they settled
before they could answer. The cost is that this part stops while they are away.

### The choice can stand, and the owner still hears of it

A correction can also leave the agreement standing. While preparing
fecf832ea the author proposed refusing certain operations and told the
owner that affected users would have to repair the result by hand.
The owner agreed. A reviewer then found a supported way to do it.
The reasons for refusing were unaffected, so correcting the advice and
telling the owner was enough. Had the owner accepted the refusal only
because no other route existed, the choice itself would have been open
again.

So the method asks to tell them in a sentence even when the choice stands. An owner who
hears nothing keeps deciding on something that is wrong. It costs them a line to read.

## What do we assume of owners and agents? `subject:we-assume-good-faith-and-someone-who-can-decide`

### Who decides, and what if nobody answers?

A willing team may disagree about who can approve a release. Someone
with clear authority can also leave a question unanswered. The first
case calls for clarifying who decides. In the second, asking more
people for an answer could bypass the person who reserved the choice.

### The project can identify who decides a reserved question `assumption:identifiable-authority`

We expect a project to have a person or group able to establish its
direction and settle the choices it reserves. Authority can vary with the
question. The person in a conversation may need to consult someone else.

Design, setup and decisions about irreversible actions rely on being able
to reach the appropriate owner when a decision is needed. An answer can
take time. A question may remain open indefinitely if the owner sets the
work aside. Work that depends on the answer can wait while independent
work continues.

If contributors repeatedly cannot identify who can decide, or owners give
incompatible directions, examine how the project assigns authority and
communicates decisions.

### Owners and agents cooperate in pursuing the project's purposes `assumption:cooperative-participants`

We design for owners who engage in good faith. They can challenge an
agent's reasoning, reject its proposals, change priorities, forget a
constraint or end a discussion without warning. An owner can also decide
that a question is no longer worth pursuing.

We also expect agents to pursue the work in good faith. We can
give reviewers the instructions from the revision under review, with the
limits `design@methodology@agent-definitions` explains.
They can still misunderstand a brief or overlook a defect. We need
independent judgement and safeguards against accidental interference.

So we do not design for an adversarial owner. Instructions on what to do when
an owner refuses or changes direction pile up, and draw attention away
from understanding what the owner wants.

An owner who holds a design discussion takes part in it, reads the answers and tries to understand them. So a method can count on what it shows them, and
needs no test of whether they read it.

Good faith lets us rely on ordinary discussion to clarify intent and correct
misunderstandings. It leaves no basis for treating silence as agreement
or assuming that an owner catches every mistake.

The methods need a useful response when cooperation pauses. They need
not extract an answer or keep a process moving against the owner’s wishes.
If work repeatedly stalls even with willing participants, examine what
the method asks them to do and whether progress really depends on an
answer.

### Where the warning about an adversarial owner comes from

The owner recalls that early methods accumulated instructions on what to do when an owner refuses or changes direction.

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

This gives nobody leave to reverse a choice in silence. Where the owner picked between ways that would all do, the pick holds until something new
separates them. `design@methodology@designs-rest-on-argument` says this, and when to ask the owner first.

### A better design can be recorded before it is built

If the owner and the agent do settle on the better design, the agreement
can enter the record before anyone has time to build it. Someone
designing a neighbouring operation can then follow it, provided the
account says what callers get today. See
`design@knowledge@design-ahead-of-implementation`. A promising
alternative that nobody has agreed to still needs to look like one.

## What may a design rest on? `subject:designs-rest-on-argument`

An agent asks whether a proposal looks right, and the owner says yes. The
design then says "the owner agreed". The next agent takes that for a decision that only the owner can undo,
and stops asking whether the solution is any good. Designs resting on approvals "became a critical defect in the past", in the
owner's words.

### Facts and arguments, never agreement

A design holds as long as its argument does, whoever brought it. In the owner's description of 0.12, "I could only bring facts
from outside (which are usually valid arguments to defend a shape above another) or a choice at a fork".

An owner approves on the strength of what the agent showed them. If the design then cites the approval, the
agent's own argument comes back looking like independent support. The approval still matters, since it lets the work go
ahead. The commit message and the plan are where that is told.

A lasting requirement becomes a goal, where the owner sees it in their own words and
can change it. It binds before that too. Some are too narrow for a goal, or the owner declines one, as they did for the oldest
Git version we support. Those stay in the design as theirs. `issue@methodology@owner-knowledge-without-a-good-home` collects such cases.

A pick between ways that would all do has to hold somehow, or each session would reopen it with its own taste.
So it holds until something new separates the ways. The reasons weighed then are recorded so that nobody mistakes them for new.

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
"preferred" a way. So a pick is recorded with both ways named, and a yes to the agent's own recommendation is no pick. A false pick does lasting harm, because the record protects a pick from change. On 26 December 2026 a session in another project,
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

## Who notices that the whole approach is wrong? `subject:owner-changes-the-direction`

An agent that meets a problem usually improves the approach it was given. It adds a check, a case or an option.
Each step is sound, and the design grows around a choice that nobody questions any more.

### Often it is the owner

This is why the owner of this project values taking part in design, in their words of 24 December 2026:

> agents are not very good at taking a completely different point of view and approach by themselves, especially when
> it would require a significant change of how the project delivers its features. This is when I can intervene to
> propose larger changes that actually solve the problems at their roots.

They were "the origin of most such changes of directions" in our recent large refactors. Three from December show how it goes.

| What the agents were doing | What the owner proposed |
| --- | --- |
| Refining a manager for workers, with its journal and server | Remove it and use the agents that a harness offers |
| Keeping Git's behaviour in three components, each with its own notes | One parent that holds how Git works |
| Adding headings to old records so that a check passes | Question the arguments in them, and recover the real ones from history |

### It takes familiarity

"But I can only do that if I get sufficient familiarity with projects and involvement in design." An owner who only hears
results cannot see what every proposal takes for granted. So a discussion of how something works is worth
having even when the agent could decide alone, and an owner who approves every step can still be losing that ability.

### What an agent can do about it

Show the owner what the alternatives share, where the same trouble keeps coming back and what a part costs to keep. Those
are the facts that let someone question the approach. An agent should also try to question it, and
`design@methodology@which-choices-the-owner-takes-part-in` does not excuse it from that.

This is one owner's experience with the agents of 2026. If agents come to propose such changes themselves, the owner still needs
the familiarity to judge them.

## How do agents come to need the owner less? `subject:autonomy-builds-on-recorded-answers`

### It is not there from the start

A new agent can know a language and a domain well and still not know who uses this
software, what for and what they may take for granted. Without that it asks, or guesses.
The owner sees the answers as the link between their participation and the autonomy of agents. In
their words of 24 December 2026:

> If the answers to such questions get properly recorded, agents will be able to fetch such answers from the record
> and act on it autonomously. So the autonomy of agents is not really supposed to exist from scratch, it is something
> that builds up over time and accumulation of knowledge

So the two goals `goal@owner-participation-in-design` and `goal@extensive-agent-assistance` do not
pull against each other. A discussion today pays for decisions that nobody has to bring back later.

### An answer that stays in a conversation is asked for again

In November 2026 the owner said that projects without Rust are not something "we officially support and
cater to". No page of the record said so. In December an agent had a setup guide written for such
projects. The sentence was quoted in a report made from the transcripts, and the agent did not notice it there. The
owner had to answer again, and the guide was removed.

Nobody had refused to record it. It came up in passing, about something else, and did not look like a decision. That is
the usual case, so the recording method asks what the owner said that a later agent would have to ask for.

### Which answers carry over

The most useful ones are true beyond the question that prompted them. They describe users, conditions of use, the
outside world or how to weigh one thing against another. Each has a place where agents look before deciding, as a goal, an
assumption, a principle or grounding. A choice for one case stays with its design.

### What could go wrong

- **An answer gets stretched.** Agents generalise rules easily, per `habit@agents@applies-a-rule-too-far`, and remarks too, per
  `habit@agents@magnifies-the-incidental`. A
  recorded answer needs the question it answered and the conditions the owner attached.
- **A reason is added.** The record once gave the owner a reason they had never stated. See
  `design@knowledge@rules-that-work-against-their-purpose`.
- **It gets old.** The owner may have changed their mind, or the users may have changed. An agent that acts on an old answer
  should say so when it reports, so that the owner can correct it.
- **The owner drops out.** Answers replace repeated questions. They do not replace the discussion of a new
  choice, which the owner needs in order to know the project. See
  `design@methodology@owner-changes-the-direction`.

We have not measured whether agents ask less as a record grows. `issue@methodology@owner-knowledge-without-a-good-home`
collects the answers that do not fit the places we have.

## Nobody used it. Is that a reason to remove it? `subject:lack-of-use-does-not-justify-removal`

### We removed things on that ground, and it was too little

While migrating our own record in December 2026, investigators searched code, history and transcripts for uses of each command
and option. Finding none, they recommended removal. For the option `--ci` of the gates, two of them concluded that it served
nobody. The owner knew what it was for, and wants it back in a better form. See `design@gates@ci-needs-belong-in-the-command`.

### Past use does not always tell you about future use

That nobody used something is an argument for removing it, and far from enough to conclude that it should go. It may be new. It may also be old and undocumented, so that no agent was ever told to use it.

Before you propose a removal, find out what the thing was for and whether that need is gone or met in another way. Then ask why it
was not used. If nobody knew about it, try telling them first. The cost of keeping it counts too. An option that makes
every change harder needs a better reason to stay than one that costs nothing.

This holds for features, options, checks, instructions and tools. It does not protect code that nothing can reach, such as a function with
no caller inside a program or in a crate we promise to nobody, since no user could ever have met it. A library function that
others may call is different. `design@knowledge-architect@this-repository-s-consumer-interface` says which of our crates are which.

### Where this comes from

The owner put it this way on 24 December 2026.

> past use is not always indicative of future use. A feature might have never been used because it is fairly new, or
> it could even be old but undocumented and no agent was told to use it, and it would end up never used, which is not
> necessarily ground for flagging as useless and needing removal.

### Why agents get this wrong

A search for uses gives a clear answer, and the purpose is often not written down. So the count decides. An agent is also
the usual user here, and it only uses what its instructions mention. A tool that agents never use can be a failure of our
instructions.

The kinds of slots in the worktree pool show it. The owner was asked to drop them because 28 of 837 agents had used one. Among the agents
that built everything, for whom kinds were made, 19 of 42 used one while an instruction mentioned them. The count of 837 included
everyone who was never told.

- `relies-on` `design@methodology@autonomy-builds-on-recorded-answers`
  The purpose is often something only the owner knows.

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

## How does the owner see that an idea was tested? `subject:a-discussion-shows-how-ideas-were-tested`

### What an agent shows is what the owner can trust

The owner cannot tell "I found nothing against it" from "I did not look", and an agent that keeps its reasoning to itself says neither. So what an agent shows is also what lets the owner trust it. The owner describes the structure of the 0.12 skill as "acting more as a proof of work than anything",
and as the reason why designs reached them more clearly than since.

Three things follow, and the method Discuss asks for them.

- **An idea is shown with its case.** For an idea of the owner that includes what was tried against it. An alternative is quickly written without any work behind it, and the result of a trial is not.
- **What shaped a proposal says what it decided.** A list of goals alone would show nothing. It also reveals a misunderstanding of the project, as the table of criteria of 0.12 was meant to.
- **Designs that change are named beforehand.** The owner follows the direction of the project through them. A change of direction is not bad, but they want to notice it.

`grounding@methodology@design-discussions-compared` has what agents showed under 0.12 and since.

### What the 0.12 skill asked

On 24 December 2026 the owner called its design skill "the best and most effective part of our old workflow". Its heart is an argued exchange in which both sides owe the same.

| What the skill asked | What goes wrong without it |
| --- | --- |
| Every proposal, whoever made it, says why it works, what it costs and what it enables or rules out | The owner approves without knowing what they pay |
| Argue for a better shape even when the owner's would work | The agent refines the approach it was given |
| Look for alternatives with real effort, and name the nearest rival with the fact that defeats it | One option is shown and looks like the only one |
| Do not assume the owner is an expert. Use drawings and pseudocode. | The owner cannot judge, and trusts |
| Check a premise before the owner rules on it | Their decision is only as good as a fact nobody checked |
| Trace what an accepted choice entails | Two agreed choices contradict each other, and nobody notices |
| Say how a vague answer was read, and do not ask for assent | A "yes to all" settles things the owner never weighed |
| Treat the request as the start and not the limit of what may be proposed | A better approach outside the request is never mentioned |
| Build evidence when both sides only repeat themselves, and accept a tie | Rounds go on without anything new to judge |

Two pieces of advice are ours, from what we saw in this repository. Keep routine questions apart from those that shape the project, since in a long list they look
the same. Answer an idea that the owner sends while you work. One of theirs waited more than half an hour, and nobody had noticed.

The skill said little on implementation architecture, which the owner saw as the root of badly argued decisions. The present method keeps its own
advice there. See `design@methodology@behaviour-discussed-first-and-then-the-code`.

### Real weight on alternatives, and none invented for the record

We do not ask to record the rival of each decision, as 0.12 did. That duty invited invented arguments, see
`design@knowledge@rules-that-work-against-their-purpose`.

That duty is easily confused with showing alternatives in the discussion, and we did confuse them. On 24 December the owner first wrote that we reduced the weight on proposing alternatives "for good reasons
overall because this tended to manufacture them", and that "showing them to me is important for my involvement". Later that day they
told the two apart. About discussions with the old skill they wrote:

> I don't remember seeing alternatives that looked excessively absurd or manufactured with the old design skill. Some were a bit
> forced, but nonetheless useful, and I think that the strong weight on considering alternatives was overall good at improving final designs.

And about the record: "I saw quite a few of them ending in record though, our record rules clearly manufactured them." So put real weight on
looking for alternatives before a choice, and show the strongest. The commit message keeps those that were really weighed, and a design only one that someone is likely to propose again.

Some old discussions named a weak rival only to rule it out. That is fine. "Proposing a weaker alternatives and stating it is dropped is not something to guard
against I think", the owner wrote. It shows them what was considered, and they may see more in it than the agent did.

Test even the claim that there is no plausible rival. A quota for every point rewards
inventing weak options and makes the chosen shape look better without testing it. So one strongest way is asked for a choice that matters, and an agent can say that it looked and found none.

### Give proposals the same opportunity to improve

The owner might bring an observation and a tentative solution while
the agent has already explored several refinements of its own proposal.
Comparing those versions directly rewards the attention given to one
side. Develop a workable version of each, including adaptations that
would answer objections. Agreement needs no invented disagreement.

Discuss the criteria as well as the solutions. For example, asking
which procedure ensures every review step happened would have hidden
a better question for this project. Which important aspects of the
work have independent readers actually examined? Changing the criterion
changed the design of the method.

A technical observation can change the comparison. A preference can
change what the owner wants even when the comparison still holds.
Explain which happened so a later reader knows what could reopen the
choice. Explaining a proposal can also prompt the owner to supply knowledge that neither
realised was relevant, such as that somebody counts the zeros which a plot would hide.

### What we saw in real sessions

Two readers studied real sessions before release 0.13. In the session that prepared the release, 56 of 77 proposals showed no
alternative and 27 stated a cost. Many were small, but large and small ones looked the same. Eleven rested on something the agent later corrected, mostly after the
owner had agreed. The same session checked or qualified 28 of 43 statements of the owner, about as well as sessions under 0.12 did. This is one reader's count of one session.
It does not show that the text of the method was the cause. Sessions under 0.12 also asked questions on facts they had not
checked, although the skill forbade it. So the advice reduces such cases at best, and independent readers found most of them.

The owner added that this session "is not really representative of a real design session". It mixed a large migration, development and design, with
observations of theirs "being injected in the middle, which is far from ordinary. It can still teach us a bit."

Before 0.12, by the owner's account, agents often proposed substantially different designs or pushed back outright. They had little opportunity to see this tested since 0.13. Whether the present form holds in long sessions is open, per `issue@methodology@does-the-design-exchange-work`.

## What does it mean that a discussion is open? `subject:nothing-is-built-while-a-discussion-is-open`

### Both can see that it is open

The owner saw "extremely different behaviours" inside a design discussion and outside it. Agents challenge much less once it is over. The owner brings new ideas in a discussion, "which can be bad or incomplete", and smaller remarks later. So the discussion is a state that both can see, and a new idea opens it again.
The other way is to ask for equal challenge at all times. We ask for that too. What the owner saw suggests to us that it does not suffice.

Agents could fail to open one. This owner sees that clearly and can redirect them, so the condition for opening stays simple. An owner who does not know the form may miss it.

The opening and the close also say what is archived, per `design@methodology@plan-lifetime`.

Discuss counts on `assumption@cooperative-participants`. The owner reads the answers and tries to understand them, so a yes covers what they were shown, and the method has no rule to test whether they read it.

### Nothing under discussion is built

Agents are strongly drawn to building what the owner seems to want. "If we do that, we'd never find the better designs", in the owner's words. So it is an essential responsibility of the method Discuss, and so is that the owner closes the discussion. The process matters here in itself, per `design@knowledge@how-much-authority-to-give-an-instruction`. A good result does not give back the chance to shape it. The other two in Discuss, to test ideas and to show a choice before it is settled, come with the owner's part in design.
A trial stays possible, since it can answer a question, and can even become the implementation later. What waits costs something when the owner is away. They were told, and did not object. A consequential choice that an agent meets while it works alone is treated the same, which is our reading of it.

The form itself, such as the rows of a proposal and the numbers, is plain instruction or guidance. "A (slightly) wrongly conducted discussion is not a reason to invalidate a design."

### A document carries the discussion over a compaction

A summary keeps the owner's "yes" more often than the proposal it answered, per `issue@methodology@recovering-context-after-compaction`. The whole exchange can be looked up, but an agent must first notice that something is missing. So it keeps what is settled and proposed in a document, and has it compared with the transcript after a compaction.

## How much goes into one round of a discussion? `subject:a-few-questions-at-a-time`

### Small batches, explained at length

"The cost of longer messages is needed for better involvement", the owner wrote on 24 December 2026. They see the gain over the old skill in "discussing and deciding over small batches at once
rather than a complete list of all subjects at hand". So to make messages shorter, take fewer questions. Do not cut the explanation of each. A list of the likely next subjects tells them what is still to come, and binds nobody.

Question numbers go on through a session. The owner finds it confusing when each batch starts at 1 again while earlier questions are open, as `grounding@methodology@design-discussions-compared` saw. No answer was found there that had gone to the wrong question.

In the session that prepared release 0.13 the batches grew and the answers became shorter. By one reader's count, the owner changed or
overruled 11 of 48 proposals, then one of the next 29. The later ones may have been better. A long list is also easier to approve than to judge.

### Why no tables of threads?

The 0.12 skill had thread states, a table of changes each round, a table of criteria with kinds and states, rules for closing a thread and a search of the record before anything could close. We left them out on purpose.
They made each round long, and some questions hard to follow. The owner names mostly the table of threads as noisy without doing real work, and also that a design "tended to be discussed in full at once". On 24 December they compared the two ways. "I think the current numbered questions are better than the old threads and summary tables
overall, especially for iterative design. The old structure was noisy and too much rigid" (Q1533, in `grounding@methodology@exchanges-with-the-owner`). The paths by which work left a discussion went with the skills they led to.

### Keep the exchange open

A menu makes a practical selection easy. Used for substantive choices
it can suggest that the useful answers are already known. Prefer
ordinary conversation and bring a few related questions together
with their reasoning. Follow an answer that changes the problem even
when this makes the remaining questions obsolete.

A fixed round limit can close an unresolved question just as new evidence appears.
The owner can stop the discussion or redirect the effort.

## Why are designing and discussing two methods? `subject:designing-and-discussing-are-two-methods`

### The owner can leave a design to an agent

The owner can leave a design to an agent, for one piece of work or by a standing instruction, and expects this to be useful more often as agents improve. Such an agent needs to know how to find and test a design, and nothing about rounds. So Design holds the first and is read before any change, and Discuss holds the second and is read when a
discussion opens. One method with a reference on code, read when the subject turns to it, would also have solved the length of the page. Discussing and designing would have stayed mixed there, and an agent can miss the moment to open the reference.

### Challenge belongs in both

Challenge is needed in both, and at any time. AGENTS.md, Design and Discuss each ask for it with a step of its own, since what an instruction tells to compare matters more than how firm it is, per `habit@agents@overweights-the-owner`. A trial could not show that the new text helps, see `grounding@methodology@trial-of-telling-agents-to-challenge-the-owner`.
If agents still give way in long sessions, look at the form of the discussion before sharpening the sentence once more.

## Why can a consistent proposal still need reconsideration? `subject:a-consistent-design-can-still-be-wrong`

### Continuity and consistency do not ask whether it is worth it

Each step of a discussion can fit the one before while the whole is no longer what anyone would propose today.

A working document helps participants recover earlier choices
(continuity). Following a changed premise to the conclusions that
depend on it helps keep the proposal consistent. Neither
asks whether the whole solution still earns its complexity.

For example, once contributors can choose their own chapter, a
command can accept a chapter name instead of selecting instructions
from the state of the work. Every local decision can make sense
while the team overlooks the possibility of reading a committed
handbook without a working build.

For convergence, return to the need with today's knowledge. A changed
premise, repeated exceptions or an approaching investment can make a
fresh comparison worth the attention. A fixed interval could interrupt
a productive exchange and still miss the moment an alternative becomes
viable. An inventory of every answer would have the same blind spot.
Keep the fuller account by subject and use short conversational
summaries where a misunderstanding would redirect the work.

## What can a change of vocabulary lose? `subject:a-new-word-can-lose-a-distinction`

### A broad word hid what an output was for

The owner described a Ventus design discussion that replaced familiar
terms, including “artifact” for an output declared for checking. The
project's earlier tool already distinguished those artifacts from
everything a study produces. The analysis of W1 in
the Ventus setup-to-protocol-design workflow retrospective of 1 December 2026 under docs/retrospective-reports
at 1c59b37d8^ describes how
the generic language of the goals carried into the protocol. A good
word for a broad purpose can hide a distinction an interface needs.

### Recover the concept and its familiar name

Recover both the concept and the language people already use for it.
Preserving a distinction under an unfamiliar name still asks every
user to learn a translation. A designer may also rediscover a familiar
engineering concept without knowing its established name. Check usage
among the intended readers before naming a public operation or explaining
it in documentation. A familiar term that implies the wrong contract
can mislead them. Prefer a precise phrase in that case.

### When a distinction deserves a name or a type

When two cases call for different treatment, naming the distinction
lets participants reason about further cases. Giving it a type can
prevent an invalid operation. These are separate benefits. A question
number can locate an exchange without naming a new concept, and a
useful concept can improve a discussion without becoming a type.
Naming every topic obscures the difference between open questions,
settled choices and different approaches to the same problem.

## How does the owner follow what the record says? `subject:owner-told-which-entries-changed-before-a-merge`

### They follow the project through its entries

The owner needs "to be aware of what enters and changes in the design record in order to be "involved" in the project". An agent that reports its choices in its own words leaves out which entries changed. So before each merge it tells what entered, what left and what now says something else, with a sentence on what each says today. This serves `goal@visibility-of-delegated-decisions`.

- **Before the merge**, since the owner can still object. An owner who allowed merging without asking is told and not asked.
- **By the agent and not by a command alone.** A command could list the entries that changed and could not tell whether their meaning did. The owner does not need the summary to be exhaustive, and a command could make it look more essential than they want it to be. After long work, where an entry is easily forgotten, the commit that gathers the records shows them all. See `issue@query@no-command-lists-the-entries-that-differ-between-two-commits`.
- **In Contribute and not in Discuss**, since small repairs and designs left to an agent change the record too.

### The commit message holds the same, for everyone else

Other contributors did not see the discussion. The message of the commit reaches them with the clone, and leads from a line of a design to the choice behind it. The text of a pull request stays with the host.

It holds the outcome, with the strongest alternative and why it lost, and not the rounds. Under 0.12 the deliberation went there. The median of 60 messages before that release was about 410 words, the longest 2,657, and the owner traced invented arguments to the moment of recording. So the message holds what was really weighed and fills no gap.

## What can a premortem reveal while the design can still change? `subject:design-premortem`

### Give the design every chance to work

Asking what might fail can produce a list of coding mistakes and
leave the proposal itself unexamined. Assume faithful implementation
and follow an ordinary use through to the disappointment. In the
record search design here, examining the combined volume of individually
reasonable reports exposed how much one reader would have to handle.
The arrangement of the work was open to change even if every reader
did an excellent job. See the record-search-workflow deliberation,
argument 35, at the parent of 8c994ace2.

A proposal needs enough detail to trace a consequence. Waiting until
all choices are settled can make the insight expensive to use. Offer
the technique when a direction becomes plausible and let the question
determine whether to investigate a premise, revisit the need or change
the design. A plausible failure alone establishes neither its frequency
nor the value of preventing it. See `design@methodology@warnings-for-failures-nobody-would-notice`
for when a warning would help a future reader.

### Recognition and acceptance are different judgements

A proposal to omit corrected mistakes from retrospective reports here
identified a risk of hiding recurring problems in instruction delivery.
Independent plan review prompted a change to preserve the recurrence.
See the slips-are-no-findings specification, premortem row 2, at the
parent of 9f2abcf47. The designer had already foreseen the failure.
Another reader could
still challenge how much the lost information mattered.

When accepting a risk carries the design, give an independent reader
room to assess its consequences. Asking only whether the designer
considered the risk would miss the very judgement worth questioning.
These cases show what the technique can uncover. They give no estimate
of how often it pays to repeat it.

### Why does Design suggest one and not order it?

An order would hold before any direction that is costly to reverse. Design counts stored data, interfaces that others use and behaviour that
users rely on among these, so it would come up in ordinary work on a library. The gain we know of is modest. A partial reading of 81 old plan
documents with a premortem found one that reopened a choice during the discussion, from the earliest weeks of that method. Most of the others it lists added something to a design that stood, such as a missing case
or a check. It searched for likely words, so it can have missed effects, and it gives no rate (3bd795956^, docs/plans/engineering-knowledge/material/design/history.md, section 3.6).

For an order speaks that agents pass over advice, per `habit@agents@treats-advice-as-optional`, and that most of the cost came from paperwork
on each cause, which is gone. If designs here disappoint in ways that a premortem would have shown, look at this again.

## How far should a technical discussion reach? `subject:behaviour-discussed-first-and-then-the-code`

### Behaviour first, then the code, with a way back

A discussion settles the behaviour, and then turns to the code in a part of its own. The owner "might be interested only in giving my words and seeing the first part", and can leave the second to the agent.

| Another way | Why not |
| --- | --- |
| Design both together, and say no more | Nothing marks the moment, and agents go from the behaviour to building. The owner then has to ask for the structure, as in `grounding@methodology@design-discussions-compared`. |
| Finish the behaviour before anyone looks at code | An architecture can show that a behaviour is very hard to build, or suggest a better one. So shapes of the code can be tried at any time, and either part can reopen the other. |

The second part starts by asking whether the thing is still worth building, and shows types and signatures and not only a description of them. Limits and the grounds for trusting the result are easy to leave out unnoticed, so the method names them. `grounding@methodology@rounds-on-code-architecture` has the discussions behind both.

### An interface can promise more than the implementation can know

A caller who lost an answer may ask to retry. Whether that means
retrieving a stored answer or paying for another operation depends on
what survives an interruption and what the caller can identify. An
owner choosing a retry command in isolation could miss that distinction.
An implementer discovering it later could silently decide who bears
the cost of uncertainty.

Follow an ordinary use and vary a consequential condition together.
Tracing who knows what at each step exposes both the missing evidence
and the point where a different interface could improve the design.
Use the same case to discuss how the implementation will be checked.
A test of a retry decision can supply a simulated observation that
the real system has no way to make.

The depth that serves `goal@owner-participation-in-design` varies.
For a scientific computation a practical approximation can change
the interpretation of the result. The owner may need to understand
the algorithm and the evidence of fidelity without reading each
function. A fixed inventory of implementation details would spend
discussion time regardless of what the owner needs to judge.

## Which parts of an example bind? `subject:an-example-says-what-it-commits-to`

### An example can be the only expression of a commitment

A command invocation can show an agreed public spelling alongside
an arbitrary identifier. Treating every detail as binding can make
an implementer distort the solution to fit a mistaken sketch. Treating
the whole example as illustrative can leave two implementers free
to produce incompatible commands.

For example, in the worktree pool planning retrospective of 5 December
2026 (W2, analysed under docs/retrospective-reports at 1c59b37d8^),
the session reported that a reader trying to implement the
plan identified eleven gaps. The command properties had been discussed
but the flags and output remained illustrations. A design should state
agreed interfaces explicitly.

State the consequential properties beside the example while participants
can clarify them. Carry that distinction into the plan, and into the
record if the design is recorded before anyone implements it. A reader can
then correct incidental details and recognise when a discovery instead
calls the agreement into question. An unmarked example alone cannot
settle the matter. Recover the agreement and check caller expectations.
Even a new command without callers may already have an agreed interface.

### A detailed sample can be forced into the project

The owner saw implementers take untested code in a detailed plan as
settled. They forced it into the project, sometimes breaking something
else, and copied its comments along. The owner now thinks this account
overstates the harm for current models. They still see little sense in
writing a whole program in a document when it could be written in
the code, where a compiler can check it.

An exact flag that scripts will use is part of the design even when the
sample around it is disposable. Say in words what has to survive. The
implementer can then replace the rest without wondering which promise
went with it.
