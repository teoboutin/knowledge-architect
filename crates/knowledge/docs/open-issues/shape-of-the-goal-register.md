---
kind: opportunity
---
# The structure of the goals may deserve a deeper revision

On 22 December 2026 the owner said: "In the long term, it might be interesting to revise more deeply
the structure of the goal register itself". The conversation was about how agents come across the goals.

Goals have stayed a list of headings in groups, while design and grounding moved to areas and subjects
with internal headings. Since then a lookup of a goal also shows the introductions around it.
The owner finds goals too atomic, since introductions then have to connect them again. They would let one subject carry several goals with their shared reasons, and would not turn each
goal into a subject. Two cases to try with any structure:

- A priority holds between goals of two groups. Can a reader discover it from either goal, and tell when it applies?
- An editor reorganises the page so that it reads better. Can they do it without changing by accident which goals an introduction qualifies?

Compare with what better delivery alone could solve, and keep the whole collection easy to read together.

## What a conversion to subjects would give and cost

On 2 January 2027 the owner saw two gains, one syntax to learn and less code to maintain, and no gain in capability. They do not want nested areas for goals, which are read whole.
An investigator built the change in a clone of fe3e920c8 and counted lines of code without comments, blank lines and tests.

| Change | Code |
| --- | --- |
| Converting the goals alone | 15 to 20 lines fewer, since a project can still declare `shape = "heading"` |
| Also retiring that declaration, per `issue@knowledge@retire-heading-registers-for-explanations` | 793 lines fewer, of 46,278, and about 23 tests |
| A variant that keeps all goals on one page | 91 lines more, so about 700 fewer in all. It did not accept goals without a group yet. |

- Without the variant our goals would become seven files. An earlier note of the owner's rulings says to keep them in one document, because "the owner reads the complete set to judge whether it expresses the project they intend" (b587c252d, docs/plans/project-foundations/project-record/README.md).
- Citations of goals stay valid, and a short script converted this project and one other. Five projects on that machine have 64 goals, and none declares a heading register. Nobody knows about other projects.
- The list in AGENTS.md silently lost its groups and order until its reader was replaced. `relies-on` a goal became accepted, although we ask for an ordinary citation.
- No test was converted. Switching the built-in shape made 400 of 1,974 tests fail, mostly through their fixtures.

### Several goals in one subject

A subject carries the goals that belong together with their shared reasons, as principles stand inside design subjects. It was built in the same clone, with `goal:<id>` on internal headings, all groups in one area file and a map of three lines.

- It saves about 700 lines too, and needs no variant for one page. Without retiring the declaration the code would grow by about 75 lines, which is an estimate.
- **It gives no new way to deliver shared reasons.** A heading of level four under a group, before its first goal, passes `check` today and comes with each goal of the group in `klarch show`. The gains are the notation, the heading level and the code.
- **A goal that lost its identifier passed unnoticed.** It looked like a section of shared reasons, left AGENTS.md, and `check` passed. Seven of the 28 goals are cited nowhere else. Today `check` reports it, so a conversion needs another sign of it.
- Every goal needs a group, which three of the five projects do not have. Subjects need no identifier. With one, a citation would probably no longer show what binds, which was read in the code and not tried.
- The patches of both trials were never on a branch. They were in the scratch directory of session 9ced6fe3, and the numbers above are what remains if it is cleaned.
