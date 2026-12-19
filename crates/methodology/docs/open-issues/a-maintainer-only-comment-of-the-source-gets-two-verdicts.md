---
kind: question
---
# Which admission rule applies to maintainer comments in guidance sources?

## Summary

Compare review standards for maintainer-only Rust and project source comments now that installed comments retire.

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The need test of skill “knowledge-architect-agent-configuration / admission-standard” caps a
statement whose only reader is the maintainer at one sentence, while its table of outcomes only
asks, for such a statement in installed text, that it move to a comment of the source. A `%%`
comment of several sentences passes one rule and fails the other.

## Details

### What

The two rules, in the installed copy of the agent-configuration skill, whose source is
file “fragments/admission-need-test.md” for the first:

- the need test, under "Whose act": "A statement whose only reader is the text's maintainer passes
  the record gate of primer “record-gate”, and is at most one sentence; in installed text it is a
  comment of the workflow's source, removed by the build, since no installing project maintains the
  installed text."
- the table "The outcomes of a need-test failure": "it is maintainer-only, in installed text | moved
  to a comment of the workflow's source where it passes the record gate, and deleted otherwise",
  beside "it is maintainer-only, in a project's own text | cut to one sentence where it passes the
  record gate and is longer, and deleted where it fails the gate".

Read one way, the cap of one sentence binds the source's comment too; read the other, the table
gives installed text no cap, only the move, and keeps the cap for a project's own text.

The instance: the `%%` comment before "**Continuous integration**" in
file “content/skills/setup/SKILL.md”, several sentences long, written by the branch on
CI for ready pull requests. Its agent-facing-text reviewer judged it passing, on the second reading,
and reported the two verdicts as met outside its task.

### Why it matters

Two reviewers of one comment can give opposite verdicts, and a writer cannot tell which rule binds,
against `goal@coherence-across-contributions`. The `%%` comments carry the reasons of the record of the
installed text, per decision “shipped-text-line-comments”, and many hold more than one
sentence.

### What would close it

A reading of the two rules by the agent-configuration skill's maintainers that states whether a
comment of the installed text's source is capped, and a rewording of the need test or of the table
so that they give one verdict.
