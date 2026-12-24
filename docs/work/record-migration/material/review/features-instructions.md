# Instructions review: recovery, registers, goals and the migration route

Revision c7d6dc85d against 81b727f3a. I saw the assignment, AGENTS.md, the role
and the owner's global instructions, and not the conversation that produced the work.

## Questions

1. Does "Could the record itself have been invented?" lead to sound judgements on
   entries of v0.12.0? Could it be over-applied? What had to be invented?
2. Would someone migrating from 0.12 meet it in time?
3. Does handbook.md help with a collection of a kind it does not mention?
4. AGENTS.md on reading the goal files: clear when and how?
5. Contradictions between passages or methods?

## Findings, most serious first

### 1. "Say that nobody has weighed it" turns a failed search into a false statement
Demonstrated on a real entry. recovery.md, "Decide what to do with each argument":

> The choice matters and you find no reason | Say that nobody has weighed it. A later reader is then free to.

Finding no reason does not show that nobody weighed it. record.md says "If the
original reason for a choice is unknown, say so." recovery.md itself asks for care
"especially for a claim that something never happened" (last section) and about
drawing conclusions from absence. The row contradicts all three and grants a freedom
on the strength of the claim.

Case: `rejected@git@index-named-by-the-caller` at v0.12.0. It attributes the idea to
nobody and says its argument is one "which no head records". A reader with the entry
and the table concludes that the option was written down only to be refused, and that
its argument was never weighed. In fact the owner made it. The exchange saved in
b29ea18bd (L556, 2026-12-05) has "our git crate has no reason to assume that the
command must always work when used during a precommit execution. It is something for
callers to determine and control". Today's calling-git.md restores that remark.
It was found by searching history, not from the record.

Suggested direction: say that no reason was found and where you looked. Keep "nobody
weighed it" for evidence of that, such as a default approved in a batch.

### 2. The table on rejected alternatives can discard useful knowledge
Demonstrated conflict between instructions; the loss is a risk. recovery.md:
"Did anyone propose it? An alternative written down only to be refused explains
little." The changelog (step 3 of the retired registers) and record.md ("an attractive
alternative likely to come up again") use another test: could somebody propose it
again? The two disagree on an ordinary entry.

Case: `rejected@knowledge-architect@testdir-for-test-directories`. The message of
25968f4cd shows an agent surveyed crates and recorded this one as "the one a session
is likely to propose" (579,476 downloads). I found no sign that anyone had asked for
it. recovery.md points to dropping it. The changelog points to keeping it. The
project kept it, in docs/design/build-and-tests.md and in grounding.

The row "Neither the choice nor the argument matters to anyone | Remove both" has a
similar weakness: it states no search that must come first. v0.12.0 has 228 such
entries, so a migrator will be tempted to decide from the text of the entry.

### 3. The migration route gives the deletion step before the warning, without a link
Demonstrated by running it. I renamed "Next release" to 0.13.0 in the slot, built a
small consumer that depends on the slot and ran
`klarch changelog knowledge-architect --from 0.12.0` (422 lines, 26 KB).

- Line 90: retired registers. Line 101, step 3: "Read each entry before you delete
  it ... Drop an argument nobody can support." It names no page.
- Line 156: `setup --handbook`, which installs the handbook.
- Line 271: the only mention of references/knowledge/recovery.md.

A migrator who reads the whole output first does meet the warning. One who works
through it in order has deleted entries by then. At line 271 the page may not exist
in their checkout yet, and the entry does not say how to get it.

Other routes. The upgrade section of setup.md says "Read what it holds before you
delete it", with no link to recovery.md. The new sentence in the AGENTS.md
description ("Read it before migrating a record written under earlier instructions")
works, but only once the new edition is installed. The 0.12 setup skill sends the
upgrader to `klarch changelog`, so the changelog is the first contact.

Suggested direction: name the page in step 3 and in setup.md, and say to adopt the
handbook before judging entries.

### 4. The status of an explanation does not reach the reader of a design that relies on it
Demonstrated by a trial. handbook.md says a status can be shown "with two things
readers already receive". That holds for someone who opens the explanation or the
inventory. I declared a rule "Provisional" and a design relying on it.
`klarch show` of the design printed the bare `relies-on` bullet with neither the
status nor the rule's title. A `tag:warning` on another rule did not show in its
design either. Code is usually written from the design, where "Code must not depend
on either reading" matters most.

The page asks authors to explain in the bullet what they take from the entry. That
helps if they do, but it is phrased for the day a status changes. Say plainly that
the design's reader does not see the status.

### 5. The shape table does not decide a mixed collection
Opportunity. My collection was dosing rules for an infusion pump: topics that designs
rely on, each signed by a pharmacist, with a review date and a possible withdrawal.
Both rows match ("other arguments build on it", "a life of its own"). `file` checks
metadata but cannot be relied on. `subject` is the reverse. The page never states this
as the tradeoff, so I had to infer it. I chose `subject`, and had to invent where the
signature and review date go (prose under the status heading) and how to find overdue
ones (nothing does).

What worked: the location and register tables, the discovery row in AGENTS.md, status
words in the README reaching every subject, the status beside the title in the
inventory, a text search for it, and the reverse listing of designs. `check` passed.
Status words placed after the list of areas vanish from `show` without a finding. The
page does state the right position.

### 6. AGENTS.md: how is clear, when is circular
Risk, minor. "Do this before a decision the goals should guide" asks a newcomer to
know what the goals cover before reading them. Someone tidying the empty-field check
of the example would not think a goal applied. A contributor making a change is caught
by investigate.md ("For a project decision, read the goals ... in full"). A session
giving only advice, or a worker, has just this sentence. A recognisable occasion would
help, such as a choice that changes what users can do or rely on.
The how is clear and accurate: file reader for the text, `show register@goal` for
titles and introductions. I ran it and it leaves out the goals' text, as stated.

### 7. The dates given for the test rule are too late
Demonstrated, minor. recovery.md says "Versions 0.6 to 0.12 of knowledge-architect did
this" of both rules, and the changelog says "records and tests written under 0.6 to
0.12". The rule on arguments does start at 0.6. The planning skill we shipped already
asked for claims "each with the test that could refute it" in v0.1.0 to v0.5.0
(crates/agent-skills/content/skills/planning/SKILL.md). A project with older tests
would wrongly exempt them. The end of the same changelog entry still says "under 0.12".

## The entries I judged

I first used the page and the entry, then history to test the judgement.

| Entry at v0.12.0 | Page alone | After history | Sound? |
| --- | --- | --- | --- |
| git, `index-named-by-the-caller` | Nobody proposed it. Drop, or say nobody weighed it. | The owner suggested it and limited the argument about hooks. | No, unless the reader searches. Findings 1 and 2. |
| git, `every-git-variable-dropped` | "Measured" with a hook built for the purpose. Keep the behaviour as grounding, the argument may go. | 9be9bdb00: an issue proposed this shape, and the agent reports that the owner wanted `check --staged` usable from a pre-commit hook. The argument holds. | Partly. The "Measured" row suggests dropping a sound argument because nobody had hit the problem. |
| root, `testdir-for-test-directories` | Not proposed by anyone. Drop. | A survey of sources, likely to be proposed again. | Doubtful. Finding 2. |
| root, `exclusion-put-to-the-owner` | Argues from a doubt, no incident, nobody lost anything. Remove. | The operating-conditions plan lists it as a rival and keeps it for a premortem doubt. I found no request for it. | Yes. |

The page works well on the last one, which is the kind it was written for. "Judge the
two separately" and "find the change that added it" are its best protection against
over-use. They come after the tables, and nothing says that the answers must come from
outside the entry.

What I had to invent: the order of work (the page says to read the old account last,
but the entry is what tells you what to search for), how far to search before calling a
reason absent, and what to do with a finding an agent made unprompted. The earlier
section on `git log -S` helped: searching for the entry's identifier led to the commit
that wrote it, whose message often says more than the entry.

## Contradictions looked for

- Findings 1 and 2 are the two I would act on.
- The changelog's "squash the branch into one commit" sits beside AGENTS.md's advice
  to commit often. They fit, since one concerns the branch and the other its end.
- record.md, handbook.md and the changelog agree on `relies-on`, `tag:warning` and
  implementation gaps for custom registers.
- foundations.md, investigate.md and AGENTS.md agree on what a goal lookup shows.

## Limits

- The changelog trial used path dependencies and a renamed heading. A real release
  also moves the version pin, which I did not exercise.
- I did not run a full migration of a 0.12 project, or watch a fresh agent do one.
- I judged four entries of 228, chosen to vary in kind. They say nothing about how
  often the page misleads.
- I did not check the page's figures (156 backups, six tests).

## Material

In this directory: `changelog-pin12.txt` (the output), `consumer/` and `dosing/` (the
trials). The slot's changelogs are restored.
