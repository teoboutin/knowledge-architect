---
kind: question
---
# Should AGENTS.md list the titles of the goals?

An agent can work for a whole session without suspecting that a goal
concerns its task. It is told where the goals are and has to decide to look.
On 22 December 2026 the owner thought of three ways to improve this. The first two
were to show the introductions in the list of goals and to tell agents to read the goals directly, and both exist now.
"Or an alternative, maybe" was to generate the titles into AGENTS.md,
which “would guarantee a certain level of reachability of goals to agents at
little cost”. They left the question open in an issue for before the next release.

A lookup of a goal and the list of all goals already show the introductions,
as `design@knowledge@reading-in-context` explains. AGENTS.md sends readers
to the file first. This issue is only about the reader who has no
reason to look yet.

## What it would cost

Measured on 24 December 2026 with a section of three lines followed by one
line per goal, holding the title and the citation, under the names of the
groups.

| Project | Goals | Section | AGENTS.md |
| --- | --- | --- | --- |
| This repository | 27 in 6 groups | 2,893 bytes | 24,701 to 27,594 bytes |
| Thaum | 13, no groups | 1,859 bytes | Not generated there yet |

At three to four bytes for a token that is about 1,000 tokens here and 600
in Thaum, for each session and each agent. Without the citations the list
is about a third shorter, but the reader has to search for the goal they
recognised.

A new project starts with an AGENTS.md of about 21.5 kB. Codex reads 32 KiB
by default, see `grounding@methodology@handbook-file-reads`. The list
competes for the rest with the project's own introduction and its map, so
it should come before the map, where a cut would not reach it.

## What a title can and cannot do

- In Thaum “Where coverage of the rules competes with speed, coverage comes
  first” tells a contributor who optimises the engine to stop and look.
- Here “Support targeted mutation testing” hides the promise that the tool
  works without our documentation model. The title leads to the goal,
  and the lookup then supplies the promise.
- A reader could take the titles for the goals. The section has to say that
  a title can leave out a condition.

## Recommendation

It was meant as an alternative to what now exists. We think it still adds something, because both of
the others need a reader who already looks for goals. Build it, with the citations and the group names, under “Reading the project
record”. The cost is small beside the file it joins, and nothing else reaches
an agent that does not suspect a goal applies. The main objection is that
no trial shows agents acting on such a list. A second one is that each change
of a title then changes AGENTS.md too. The checker reports a stale copy.

Reconsider the list if a project has so many goals that it crowds out its own
introduction. The group names alone would then be the fallback.
