---
kind: question
---
# When should the record identify the people behind a decision?

A project can assign authority to a person or a group. Different
questions can have different owners. If a record says only “the owner
decided”, a later contributor may be unable to tell who settled the
question, in what capacity or whom to consult about reopening it.

## What prompted the question

In finding W4 of 2026-10-07-knowledge-architect-workflow, two
reviewers used a gendered pronoun for the owner. The session carried
one instance into a commit message before it was caught. The installed
instructions used “the owner” and singular “they”. The incident
prompted a wider question about identifying people in project records.
The owner wanted to discuss referring to contributors by name and had
a proposal to bring to that discussion.

## Our methods would serve a team poorly

On 24 December 2026 the owner called this the main flaw left in
knowledge-architect: it would not work very well on a project with a team
of human contributors. They left the design for later.

On 25 December they ranked it behind improving the rest of
knowledge-architect. For now they mostly use it in projects where they are
the only developer. Support for teams also needs more than a design
discussion: it has to be tested with a real team, which is hard to arrange.

A consumer project showed some of it that day. Two people work on it with
the same authority.

- Its records say "the owner" for both. For the part that the second
  person built, the text alone does not tell whose decision it holds. Only
  the authors of the commits give a hint.
- A session does not know which of the two it is talking to unless it
  reads the Git configuration, which no method asks for.
- What each of them knows differs, so the best person to ask depends on
  the question.
- We proposed that agents hold one of them to certain subjects. The owner
  refused: people settle between themselves who may change what, and agents
  need not judge it.

That project now names both people in its own guide, with what each brings,
and at first asked for the name of whoever made a decision. It has changed that
rule since, so this account no longer says how it works there.

## Which questions remain separate?

- Who can settle the question now? See `assumption@identifiable-authority`.
- Who actually made a particular decision, and how should a later
  reader recover that information?
- How should contributors refer to people in prose?

A named speaker may be reporting a group decision. The person with
authority today may have had no part in the original discussion.
Knowing one identity would leave the other question open.

## Re-entry

Return to this question when the owner takes up work for teams or brings
the proposal to design.
Settle early how the result would be tried with several people.
Examine cases involving several contributors before choosing what
to record or how to represent it.
