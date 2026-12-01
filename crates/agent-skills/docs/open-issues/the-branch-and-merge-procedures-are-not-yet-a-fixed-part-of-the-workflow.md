---
kind: todo
---
# The branch, git and merge procedures are not yet a fixed part of the workflow, which would make the gates library and one merge invocation asks

## Summary

The owner reported a plan to make a large part of the procedures of work on a branch, of git and of
the merge a fixed part of the workflow. Under that plan, the installed text relies on the gates
library and on one merge invocation of the gates command, and both become asks of every target
project, per `design@knowledge-architect@ask-by-reliance`, the invocation's flag being the one
`issue@gates@the-library-has-no-merge-verdict` names. Today no installed text relies on either, so
neither is an ask; the gates command itself is one, per `design@agent-skills@one-gates-command-ask`.

## Details

### What

- `skill@knowledge-architect-development` runs the project's one gates command before each commit,
  whatever its implementation; only the setup skill names the gates library and `cargo x gates`,
  as the shape it recommends, per `design@agent-skills@gates-convention`, and no installed
  instruction names a merge invocation.
- The merge invocations differ between target projects: this repository merges on
  `cargo x gates --require-rebased`, thaum on `cargo --locked x gates --merge-ready`, and rootpoint
  on bare `cargo x gates`.
- The gates library holds no merge mode, which `issue@gates@the-library-has-no-merge-verdict`
  holds: one flag that runs every gate a merge owes.
- The fixed procedures keep to
  `design@agent-skills@installed-text-requires-no-ci-and-no-pull-request`: they run locally, or are
  an offered shape a project takes or leaves whole.
- The installed set holds no skill for work on a branch, which
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing` holds; the
  plan reported here is wider, since it fixes the procedures and the invocation they run.

### Why it matters

While the procedures are each project's own, each target project merges on an invocation of its
own, and a procedure that one project refines reaches no other, against
`goal@generic-tools-and-procedures-are-shipped`.

### What would close it

A design discussion under `skill@knowledge-architect-design` that fixes the procedures; the head
that makes the installed text rely on the gates library and on the merge invocation states both
asks, and the setup skill's list of the asks, `design@agent-skills@asks-stated-in-installed-text`,
gains them; the gates library holds the merge mode of
`issue@gates@the-library-has-no-merge-verdict`.
