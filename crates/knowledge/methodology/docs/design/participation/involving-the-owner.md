# Involving the owner

Which choices the owner takes part in, what an agent does alone, what follows when an answer is missing or rested on a wrong premise,
who notices that a whole approach is wrong, and how the owner keeps following the project.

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
They added that "such decisions reach me at some moment". So that a choice was not reserved does not alone make it the agent's. They confirmed this on 2 January 2027, and `goal@owners-get-the-project-they-intend` says it.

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
- **The owner drops out without having chosen to.** Answers replace repeated questions. They do not replace the offer to discuss a new
  choice, through which an owner comes to know the project. An owner can decline it, per `goal@owner-participation-in-design`, and
  one who does not answer has not declined. What is lost then is in `design@methodology@owner-changes-the-direction`.

We have not measured whether agents ask less as a record grows. `issue@methodology@owner-knowledge-without-a-good-home`
collects the answers that do not fit the places we have.

## How does the owner follow what the record says? `subject:owner-told-which-entries-changed-before-a-merge`

### They follow the project through its entries

The owner needs "to be aware of what enters and changes in the design record in order to be "involved" in the project". An agent that reports its choices in its own words leaves out which entries changed. So before each merge it tells what entered, what left and what now says something else, with a sentence on what each says today. This serves `goal@visibility-of-delegated-decisions`.

An owner who stays out of the design gets explanations too, although they may not read them. An explanation that exists has a better chance of being read than one that does not, and the owner would
rather have one than a silent change, whatever it costs.

- **Before the merge**, since the owner can still object. An owner who allowed merging without asking is told and not asked.
- **By the agent and not by a command alone.** A command could list the entries that changed and could not tell whether their meaning did. The owner does not need the summary to be exhaustive, and a command could make it look more essential than they want it to be. After long work, where an entry is easily forgotten, the commit that gathers the records shows them all. See `issue@query@no-command-lists-the-entries-that-differ-between-two-commits`.
- **In Contribute and not in Discuss**, since small repairs and designs left to an agent change the record too.

### The commit message holds the same, for everyone else

Other contributors did not see the discussion. The message of the commit reaches them with the clone, and leads from a line of a design to the choice behind it. The text of a pull request stays with the host.

It holds the outcome, with the strongest alternative and why it lost, and not the rounds. Under 0.12 the deliberation went there. The median of 60 messages before that release was about 410 words, the longest 2,657, and the owner traced invented arguments to the moment of recording. So the message holds what was really weighed and fills no gap.
