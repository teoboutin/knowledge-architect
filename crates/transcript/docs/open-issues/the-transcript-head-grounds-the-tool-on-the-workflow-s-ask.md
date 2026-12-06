---
kind: defect
---
# The head of the `transcript` command grounds the tool on the workflow's ask, where the goal it cites takes a task in only by the owner's decision

## Summary

`design@transcript@transcript-command-reads-any-project` argues that knowledge-architect provides
the `transcript` command under `goal@tasks-a-tool-does-better-are-the-tool-s` because "The task it
takes from sessions is one the installed text asks of every project that adopts the workflow". The
goal's own text says the opposite of that ground: "A task is taken in by a decision of
knowledge-architect's owner, never because the workflow asks it." The head records no take-in by
the owner, so its citation of the goal stands on a premise the goal refuses.

## Details

### What

Reproduce with `cargo klarch show design@transcript@transcript-command-reads-any-project`, in
`register@transcript@design`, and `cargo klarch show goal@tasks-a-tool-does-better-are-the-tool-s`.

- The head's second paragraph: "The task it takes from sessions is one the installed text asks of
  every project that adopts the workflow, with no procedure of this repository's own, so it is a
  published crate's to automate, not the maintenance tool's, per
  `design@xtask@a-local-task-is-the-maintenance-tool-s`: `goal@tasks-a-tool-does-better-are-the-tool-s`
  has knowledge-architect provide the tool, so that each session of a target project gets the same
  result."
- The goal's title makes the take-in its condition, "once knowledge-architect's owner has taken the
  task in", and its last sentence reads "A task is taken in by a decision of knowledge-architect's
  owner, never because the workflow asks it."

Two premises are mixed in the sentence:

- that the task is a published crate's rather than the maintenance tool's, which
  `design@xtask@a-local-task-is-the-maintenance-tool-s` decides on whether the task is this
  repository's own or every adopting project's; the workflow's ask is a fair ground for that
  placement;
- that knowledge-architect provides a tool for the task at all, which the goal grants only on the
  owner's take-in; the workflow's ask is the ground the goal excludes.

Ruled out, by a search at the commit that opens this entry:

- No text of the record states a take-in of the transcript task by the owner:
  `grep -rn -i "taken in\|took in\|took the task in" --include=*.md crates/*/docs docs/design`
  returns take-ins for the history tasks, the mutation tool, the record search's verdict files and
  closing sections, the record search's workflow and others, and none for the transcript command.
- The spec that planned the command, deleted from docs/plans/specs/ after its work landed (its
  first commit is "[plans] The spec of the transcript command: list, show and search over Claude
  Code's sessions"), cites no such goal: the goal did not exist then, and the head's citation of it
  was added later.

Not established: whether the owner took the task in. The spec's record shows the owner raising the
need and approving the command's verbs; whether that is a take-in under the goal is the owner's to
say, since the goal reserves the act to the owner.

### Why it matters

A head stands on its argument, and a premise the goal it cites refuses leaves the head's ground
under that goal empty: a later session reading the head learns a rule the goal forbids, that the
workflow's ask is enough for knowledge-architect to provide a tool. It strains
`design@transcript@transcript-command-reads-any-project`, and it threatens
`goal@tasks-a-tool-does-better-are-the-tool-s` directly, by reading its condition as met where the
goal says it is not. The same question, the owner's take-in of the transcript tasks, is put to the
owner for `design@transcript@transcript-query-verbs` by the design audit of slice 2 of the
milestone of the consumer interface; the owner's answer there may answer this entry too.

### What would close it

The owner's word on whether the transcript task was taken in. Then the head's second paragraph is
rewritten: the take-in recorded "on the owner's word" as the ground for providing the tool, with
the workflow's ask kept only as the ground for placing it in a published crate rather than the
maintenance tool, per `design@xtask@a-local-task-is-the-maintenance-tool-s`; or, where the owner
did not take it in, the head's citation of the goal removed and its ground argued again under
`skill@knowledge-architect-design`.
