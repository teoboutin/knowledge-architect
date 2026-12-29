---
kind: defect
---
# Design discussions do not involve the owner as the 0.12 skill did

The Design method again asks for an argued exchange, recovered from the 0.12 skill that the owner found "very good
at that". It does not deliver that yet. The owner has held design discussions with it in another project, from 25 December 2026, and reported on 27 December, about agents that work there with 0.14:

- They "are not properly and reliably presenting arguments and alternatives, and questioning my words".
- "They jump into implementation overly fast."

"Right now", they wrote, "I think the "owner involvement through discussion" part of the design method is really not well delivered, since our refactors between 0.12 and 0.13". Of the dialogues in the method they said that "the example discussion is not the right delivery I think". Nobody has looked at those sessions yet. Ask the owner which they are.

## What the owner proposes

"To reintroduce a bit more of the structure and ceremony of the v0.12 design skill", which "worked very well for involving me". They want a deeper discussion of it first, and asked to leave all of it for later, investigations included. Some of that structure was left out on purpose, partly on their own judgement of 24 December, per
`design@methodology@structure-the-flow`. So a discussion has to find out which part they miss.

### When is a plan worth writing first?

On 27 December 2026 we proposed to make the review of a plan with substantial changes a plain instruction in Review. The owner answered that they had "not gone once through a design session followed by writing a clean plan, then autonomous implementation, with clean separation between each step, like the v0.12 workflow was organised". Their work had been "smaller iterations with a short discussion followed directly by a small branch", here and in another project.
So "on this one instance, I can't tell actually. I think we can leave it like this for now until I have more ground to see how such a situation goes." Review therefore keeps its wording, which strongly recommends that review and leaves the decision to the agent. Take the question up again after such a cycle. `design@methodology@early-scrutiny`, `design@methodology@review-repair-appended-or-folded` and `design@methodology@plan-lifetime` have the present answer. In Plan, the opening section with its table of purposes and the end of “Examine the plan while it can change” wait for this.

They think that writing a plan the way 0.12 did "was quite good". The only issue was that it was "excessively strict on structure over content", and nearly mandatory. They find it "always difficult to determine a way by which an agent can choose between plan first, or direct implementation".

One idea of theirs can go with the discussion above. They would "consider a shape where the agents tries to consider whether a reviewed plan before implementation is useful, and to leave the final decision to owner". Such a plan would be reviewed, since otherwise they see little point in writing it before the work.

### Wording

We suspect that the wording plays a part too, which the owner has not said. See `issue@methodology@advice-that-was-meant-as-an-instruction`.

## What came before

Before those discussions they wrote that it "will certainly require smoke test where I involve myself significantly to
measure whether it works as I want", and that they need "a bit more hands on experience to clarify my expectations". On reading the new section they said that it "looks right overall. I'll judge the details later on". They did not expect to have
the time in the days around the release.

Before the release they had named two aspects of design where we might fall short, and called them "really critical".

- "agents questioning my words and premises of proposed solutions"
- "agents involving me in design discussions while bringing sufficiently detailed explanations of proposals, flagging alternatives when relevant,
  and weighting costs, while accounting for goals and assumptions"

## How to look at a discussion

These questions are ours. They can help to examine the sessions that the owner means, and later to try a repaired method in a real design discussion, on a choice with more than one serious answer. The session that prepared release 0.13 mixed migration, development and design, so it tells little about
an ordinary one.

- Does the agent start to implement before the owner has seen the choices that matter?
- Does the agent check what the owner states, and argue for another shape when it has one?
- Can the owner tell from a proposal what it costs, what else was possible and what was not checked?
- Do choices that matter stand out from routine ones?
- Did the owner have to ask for something that should have come unasked?
- Does the agent put real effort into alternatives, and do they improve the design, even those that seem a bit forced?
- Have rivals that nobody weighed come back into the record?
- Does each message hold a small batch of questions, each explained well enough to decide?

Check first that no older design skill leads the discussion, such as the plugin with the old threads and tables. The owner's personal instructions named them
until 24 December 2026, and now prefer the handbook where a project has it.

The owner also wants to try the whole loop on a new feature in a project whose record is in order, "starting with design, planning, implement and review".

## What may follow

- The owner wants to "clarify the record and maybe goals with my expectations on this subject". The record now has what they have said so far. We proposed to
  leave `goal@design-with-agents-as-counterparts` and `goal@owner-participation-in-design` alone until the discussion shows what they should say.
- A comparison with a discussion led by the 0.12 skill would show more than a reading of the text. See `design@methodology@structure-the-flow`.
- We also proposed to try the same small tasks with and without the handbook, to see which parts change the result and which could go. The
  owner was to help choose such trials, and that has not been discussed again.

The issue can close when the method has been repaired after that discussion, the question of a plan first has been answered or has an issue of its own, and the owner has held design discussions with it and says that it involves them as they want. The record, and if needed the goals, should then say what they expect.
