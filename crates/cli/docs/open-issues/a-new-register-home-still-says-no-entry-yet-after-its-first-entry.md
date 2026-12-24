---
kind: opportunity
---
# Starting text can claim a register is empty after it gains entries

In `path@cli@src/create/command.rs`, `home_text` writes “No entry yet”
for goals and other heading registers. Once a contributor adds the
first entry, the introduction can contradict the record beneath it.
The checker can accept both the introductory prose and the new entry.

## Where the problem still applies

Review originally found the sentence above four issues in the Git
component. Today's scaffold skips empty file and plan registers,
and its built-in design and grounding introductions describe their
purpose. The original issue example no longer tests this behaviour.
Try adding the first goal after initialisation instead.

## Lead

Revisit the description of starting text in
`design@model@nothing-of-a-project-is-compiled-in` alongside the writer.
Describe what belongs in the register. A description that remains
accurate after an addition needs no special update or check.
