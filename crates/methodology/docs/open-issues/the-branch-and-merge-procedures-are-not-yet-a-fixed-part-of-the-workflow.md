---
kind: todo
---
# The branch, git and merge procedures are not yet a fixed part of the workflow, which would make the gates library and one merge invocation asks

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

The owner reported a plan to make a large part of the procedures of work on a branch, of git and of
the merge a fixed part of the workflow. Under that plan, the installed text relies on the gates
library and on one merge invocation of the gates command, `cargo --locked x gates --merge-ready`,
the gates library's merge mode, per `design@gates@merge-checks-behind-one-flag`, and both become asks of every target project, per
`design@knowledge-architect@ask-by-reliance`. Today no installed text relies on either, so neither is an ask; the
gates command itself is one, per decision “one-gates-command-ask”.

## Details

### What

- skill “knowledge-architect-development” runs the project's one gates command before each commit,
  whatever its implementation; only the setup skill names the gates library and `cargo x gates`,
  as the shape it recommends, per decision “gates-convention”. The setup
  skill names two merge invocations, each in a shape it offers a project to take or leave whole:
  the one its CI snippet runs, and `cargo --locked x gates --merge-ready`, the run of the gates
  library's merge mode; no installed instruction relies on a merge invocation.
- The merge invocations differ between target projects: this repository merges on
  `cargo --locked x gates --merge-ready`, thaum on the same invocation of a runner of its own,
  rootpoint on bare `cargo x gates`, and ventus on `--require-rebased`, which the gates library
  takes up to 0.11.0 and replaces with `--merge-ready` after it.
- The fixed procedures keep to
  decision “installed-text-requires-no-ci-and-no-pull-request”: they run locally, or are
  an offered shape a project takes or leaves whole.
- The installed set holds no skill for work on a branch, which
  `issue@knowledge-architect@the-workflow-has-no-skill-for-branch-work-or-releasing` holds; the
  plan reported here is wider, since it fixes the procedures and the invocation they run.

### Why it matters

While the procedures are each project's own, each target project merges on an invocation of its
own, and a procedure that one project refines reaches no other, against
`design@knowledge-architect@shared-product-scope`.

### What would close it

A design discussion under skill “knowledge-architect-design” that fixes the procedures; the head
that makes the installed text rely on the gates library and on the merge invocation states both
asks, and the setup skill's list of the asks, decision “asks-stated-in-installed-text”,
gains them, among them the gate `clean` kept in a project's list and an ignore rule covering
`target/`, which the merge mode needs.

### Leads

The owner reported the shape the plan aims at:

- the gates command takes one explicit invocation before a merge, under a fixed name, which the
  workflow can then ask for exactly before a merge;
- the shipped git procedure covers everything but how the merge itself is done, which leaves a
  target project two shapes: a local fast-forward merge to the main branch after the gates, then a
  push; or a pull request with continuous integration.

The session adds to those leads:

- the fixed name is `--merge-ready`, the owner's choice, and the invocation
  `cargo --locked x gates --merge-ready`;
- the first shape is the one thaum's record argues, in
  `path@elsewhere@thaum/tools/xtask/docs/design.md`, and the second the one this repository follows,
  per `design@knowledge-architect@main-is-guarded-by-a-ruleset`;
- both shapes run the same invocation, before the merge or in the CI run the merge waits for, which
  is what lets one procedure serve both.

thaum's move to the published library is the owner's plan, as the gates issue on the library's
merge verdict recorded before it closed. Its moment is thaum's move of its pin to a version that
ships the merge mode, where its own runner, which holds its own `--merge-ready`, goes, by the rule of
decision “upstream-tool-loop” for a project's own copy of a shipped tool.
