---
kind: todo
---
# The branch, git and merge procedures are not yet a fixed part of the workflow, which would make the gates library and one merge invocation asks

## Summary

The owner reported a plan to make a large part of the procedures of work on a branch, of git and of
the merge a fixed part of the workflow. Under that plan, the installed text relies on the gates
library and on one merge invocation of the gates command, `cargo --locked x gates --merge-ready`,
which `spec@plans@gates-merge-mode` plans, and both become asks of every target project, per
`principle@ask-by-reliance`. Today no installed text relies on either, so neither is an ask; the
gates command itself is one, per `design@agent-skills@one-gates-command-ask`.

## Details

### What

- `skill@knowledge-architect-development` runs the project's one gates command before each commit,
  whatever its implementation; only the setup skill names the gates library and `cargo x gates`,
  as the shape it recommends, per `design@agent-skills@gates-convention`, and no installed
  instruction names a merge invocation.
- The merge invocations differ between target projects: this repository merges on
  `cargo x gates --require-rebased`, thaum on `cargo --locked x gates --merge-ready` of a runner of
  its own, rootpoint on bare `cargo x gates`, and ventus on `--require-rebased`.
  `spec@plans@gates-merge-mode` plans the gates library's merge mode, `--merge-ready`, which
  replaces `--require-rebased`.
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
gains them, among them the gate `clean` kept in a project's list and an ignore rule covering
`target/`, which the merge mode needs.

### Leads

The owner reported these as the shape the plan aims at:

- The gates command takes one explicit invocation before a merge, under a fixed name, so the
  workflow can ask for exactly that run before a merge: `--merge-ready` is that name.
- The shipped git procedure covers everything but how the merge itself is done, and leaves a target
  project two shapes:
  - a local fast-forward merge of the branch into the main branch once
    `cargo --locked x gates --merge-ready` passed on its head, then a push of the main branch, the
    shape thaum's record argues, in `path@elsewhere@thaum/tools/xtask/docs/design.md`;
  - a pull request whose CI runs `cargo --locked x gates --merge-ready`, the merge done through the
    forge once that run passed, the shape this repository follows, per
    `design@knowledge-architect@git-flow`.

  Both run the same invocation, which is what lets one procedure serve both.

thaum's runner, which holds its own `--merge-ready`, goes at thaum's move of its pin to a version
that ships the merge mode, by the rule `spec@plans@gates-merge-mode` records for a project's own
copy of a shipped tool.
