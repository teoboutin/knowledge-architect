---
kind: todo
---
# The branch, git and merge procedures are not yet a fixed part of the workflow, which would make the gates command and one merge invocation asks

## Summary

The owner reported a plan to make a large part of the procedures of work on a branch, of git and of
the merge a fixed part of the workflow. Under that plan, the installed text relies on the gates
command and on one merge invocation of it, and both become asks of every target project, per
`design@knowledge-architect@ask-by-reliance`, with `--merge-ready` as the flag of the merge
invocation, the name the owner chose. Today no installed text relies on either, so neither is an
ask.

## Details

### What

- Only the setup skill names the gates command, `cargo x gates`, and it recommends it, per
  `design@agent-skills@gates-convention`; no installed instruction runs it, and no installed
  instruction names a merge invocation.
- The merge invocations differ between target projects: this repository merges on
  `cargo x gates --require-rebased`, thaum on `cargo --locked x gates --merge-ready`, and rootpoint
  on bare `cargo x gates`.
- The gates library holds no merge mode, which `issue@gates@the-library-has-no-merge-verdict`
  holds: a flag `--merge-ready` that runs every gate a merge owes.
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
that makes the installed text rely on the gates command and on its merge invocation states both
asks, and the setup skill's list of the asks, `design@agent-skills@asks-stated-in-installed-text`,
gains them; the gates library holds the merge mode of
`issue@gates@the-library-has-no-merge-verdict`.
