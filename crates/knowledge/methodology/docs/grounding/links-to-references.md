# Whether agents open the references that a method links to

## Do agents follow a link when its occasion arises? `subject:links-to-references`

On 27 December 2026 we looked through the Claude Code transcripts of one machine, from this repository at 9592eba11 and another project that uses the handbook. The references had existed for about a week. We counted a page as opened when a call read it and returned its
text, and as named when the first message to the agent mentioned it.

### When a link in a method was all they had

| What the agent did | Page | Opened it first |
| --- | --- | --- |
| Wrote a grounding subject, page not named | knowledge/grounding.md | 0 of 12, of which 10 had received the link. Two of the 12 opened it later. |
| Created a design file | knowledge/organisation.md | 0 of 18, of which 14 had received the link. Twelve had a brief with its own advice on organising. |
| Edited the sources of the handbook after reading Author, which links the page for that | handbook.md | 6 of 10 |
| Did the same after reading only methods that link it beside another subject | handbook.md | 1 of 17 |

The link for grounding was “When writing a grounding subject, see”, so it named the occasion.

A second count, with a looser filter over both projects, took every transcript that wrote a heading with an identifier under docs/grounding. About 30 had received the link and were not told to read the page. Two opened it first.

### When an assignment or a role told them to read

Eleven writers got the same brief on 24 December 2026. It said “Read first, in full” of four methods and of prose.md. All read the methods and 10 read prose.md. It did not name the two references that Record links to. None of the seven who wrote grounding opened
the one, and none of the four who created a design file opened the other.

Roles that say to read a page were followed in 13 of 13 and 113 of 120 runs. “Use” ranged from 10 to 83 percent and “See” from 22 to 86, so the verb alone does not explain it. A page about the whole task was opened more than an aid for one step.

In the other project 94 workers got one reading list in the same words. Between all and none of them opened a page on it, depending on their part of the work. They seem to judge whether a page concerns them.

### What this leaves open `tag:applicability`

- Wording, position and who gives the instruction changed together. No method had an instruction to read a reference, so that is untested. AGENTS.md did not say to read them either.
- We did not compare the work of those who opened a page with that of the others. Perhaps nothing was missed.
- Nearly all were agents working on an assignment. Few sessions with an owner are in it, and no Codex session that tells anything.
- Many runs came from the same few batches, so they are not independent.
- AGENTS.md lists every reference with its occasion too. So the link in the method was never the only pointer.

To count again, take the transcripts that add a `subject:` heading below docs/grounding, and look for an earlier call that reads the reference.
