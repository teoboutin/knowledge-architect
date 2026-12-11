---
kind: design
---
# Bounded work has no skill that orders the activities it carries, and the premortem's outcomes are ruled in the design skill

## Summary

Bounded work is carried from the design skill's bounded path, and each of its tasks by the skill of
its own activity: decision recording, agent configuration, development, issue tracking, review. No
text orders those activities, or lists what the work owes before it is called done and sent to
review. The owner reported that the last few pieces of bounded work often had lapses, in particular
in what the commit message records of the design discussion, which cost many repairs. The owner also argued that the
design skill writes the premortem but needs its outcomes only at the end of the work, where the
tripwire admission is ruled; this suggests that the admission belongs where the work is carried
and harvested. Both point to a short skill for bounded work, which was considered and dropped
when the planning and plan-execution skills were split.

## Details

### What

- The rival "a skill for bounded work" lost in the commit "[agent-skills, check, plans] A plan
  document is carried out from a skill of its own", thread #bounded-path-home, on the reason that
  bounded work "has no procedure of its own". The owner argued against that reason: each task of
  bounded work is carried by a specific activity, but ordering those activities and not forgetting
  any of them is itself a procedure, which bounded work owns. Its likely shape, as the owner
  proposed it: a very short skill, such as a concise checklist of everything to carry before
  the work is called done and a review is sent.
- The owner reported that the last few pieces of bounded work had lapses, in particular in what
  they recorded of the design discussion in the commit message, per
  `skill@knowledge-architect-decision-recording@three-homes`, and that those lapses led to many
  repairs. Not measured here: no count of such repairs over the history was taken.
- The tripwire admission test, the four conditions of the fragment
  `path@agent-skills@fragments/tripwire-admission.md`, ships in the design skill's step 7, the
  premortem, per `design@agent-skills@tripwire-admission-test`, and is applied "at the end of the
  work that implements the decision", per
  `skill@knowledge-architect-decision-recording@ruled-tripwires`. The owner argued that the design
  skill needs to write the premortem, since a cause can reopen a thread, but that deciding its
  outputs, such as the tripwires admitted, comes later, as part
  of carrying the work and harvesting it. The owner thinks that a premortem cause no longer reopens
  a thread at all, and reported that it did when the design skill was less thorough.
  Not established: no measurement over recent design discussions was taken.

Instances seen: the lapses the owner reported; the placement of the admission test, read in the
installed design skill, step 7, and in `design@agent-skills@tripwire-admission-test`.

Suspected mechanism: the bounded path's end is reached through several skills, each loaded for its
own act, and nothing loaded at the end lists the acts the work still owes, so one is forgotten.

### Why it matters

Each lapse at the end of bounded work costs a review round and a repair commit, and a record left
incomplete is read by later sessions as the decision's record, against
`goal@records-reach-their-reader`. A step a session applies only at the end, delivered in the text
it loads at the start, is an instruction away from its moment, a kind of cause of
`design@agent-skills@root-cause-repair`. A skill for bounded work would reverse
`design@agent-skills@bounded-path-in-design` in part, and would move what
`design@agent-skills@tripwire-admission-test` places in the design skill.

### What would close it

A design discussion, under `skill@knowledge-architect-design`, that weighs a skill for bounded work
against the defeating reason of #bounded-path-home, with the owner's argument above as its new
argument, and decides where the premortem's outcomes are ruled. Either a skill is written and the
two heads above are rewritten, or the discussion records why the order of activities needs no text
of its own, and this entry closes.

### Re-entry point

The design discussion of
`issue@agent-skills@the-design-skill-states-its-paths-and-its-search-apart-from-where-they-apply`,
which reorders the same skill, or the next change to the hosts of
`path@agent-skills@fragments/tripwire-admission.md`, whichever comes first.
