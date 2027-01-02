# Is this still the right design?

How to question a design that exists or seems settled. One can return to the need, imagine how it disappoints, look at what its words hide
or ask why nobody uses it.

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
