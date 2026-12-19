---
kind: design
---
# The workflow assumes one owner, unnamed, which a project with several contributors does not have

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The installed text gives the questions the record does not settle to "the owner", a single person
it never names. A project with several contributors has several people who rule, and a record that says "the owner ruled"
does not say who. The owner's stated goal: refer to contributors by name in a project's documents.
Raised from finding W4 of 2026-10-07-knowledge-architect-workflow.

## Details

### What

The instance: two reviewers referred to the owner with a gendered pronoun ("Ask him", "his words"),
and the session copied one into a commit message before it was caught. The installed text itself
writes "the owner" and the singular "they", as "Their explicit word" in
file “content/skills/design/SKILL.md”, and never a gendered pronoun. No installed text
says how to refer to the owner.

The pronoun is part of a larger problem: the workflow expects one unnamed owner, which cannot work
in a project with several contributors. The owner asked for an issue on
that larger problem, not handled at once, and has a solution in mind, to be detailed in the design
discussion that handles this issue. The owner gave its goal as referring to contributors by name in
a project's documents.

Where the assumption is stated: the expectation set of the design skill, in
file “content/skills/retrospective/SKILL.md”, "The owner is the person who can
decide what is the owner's"; and `assumption@identifiable-authority`. What is the owner's
is the set of questions primer “question-authority” gives the owner, so a decision on who rules
inherits that set as the questions a person rules on.
The primer's primer “coined-terms” restates the term "the owner" in one sentence, with its pointer
to skill “knowledge-architect-planning / planning-terms”, so a decision on who rules changes that
sentence too.

The suspected mechanism, in one sentence: the workflow models authority as one anonymous role, so
nothing in its text or its record can say which person ruled.

### Why it matters

`assumption@identifiable-authority` promises that the owner decides the forks and sees each
decision reported.
With several contributors, a ruling recorded as the owner's cannot be traced to the person who gave
it, and `goal@accessible-adoption` does not hold for such a project.

### Re-entry

A design discussion raised on the owner's word, in which the owner details the solution they have
in mind.

### What would close it

A decision on how the workflow names the people who rule, recorded and built in the installed text.
