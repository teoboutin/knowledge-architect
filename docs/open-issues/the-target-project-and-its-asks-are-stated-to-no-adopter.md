---
kind: todo
---
# The five conditions of a target project, and that nothing is guaranteed outside them, are stated to no adopter outside eight READMEs

## Summary

This observation concerns the former installed suite. Recheck it against current guidance
and its implementation. Historical identifiers below, including in quotations,
use slashes between their parts.

`design@knowledge-architect@development-scope` defines a target project by five conditions, says that
knowledge-architect asks more of one, and guarantees knowledge-architect's working only as far as a
project follows what knowledge-architect asks. The setup skill lists the asks, per
design / agent-skills / asks-stated-in-installed-text, and says that nothing is guaranteed where one
is not followed; it states neither the five conditions nor that nothing is guaranteed outside them.
Only the READMEs of `model`, `check`, `cli`, `query`, `transcript`, `create` and `testing` among
the published crates state the five conditions, each as a copy of the goal's list. The README of `worktree-pool`
states them in one sentence with its pointer to the goal. A text still offers
what the asks rule out.

## Details

### What

- The setup skill states the asks in skill / knowledge-architect-setup / asks-of-a-project, with
  the limit of the guarantee where an ask is not followed, and states neither the five conditions
  nor that nothing is guaranteed outside them.
- The README of `worktree-pool` states the conditions in one sentence with its pointer to the
  goal, the limit of the guarantee, and the ask its `take` relies on, that the project's ignore
  files or the clone's `.git/info/exclude` ignore `target/`.
- The README of `gates` states what its gate `clean` asks of a project, an ignore rule covering
  `target/` among them, and neither the five conditions nor the limit of the guarantee.
- The READMEs of the published crates other than `model`, `check`, `cli`, `query`, `transcript`,
  `create`, `testing`, `worktree-pool` and `gates` state neither the five conditions, nor the asks,
  nor the limit of the guarantee.
- A text still offers what the asks rule out: `init --vcs none`, per
  `design@create@init-runs-git-init`, writes a project that is no git repository, a state that does
  not follow the git ask and whose working the goal does not guarantee.

### Why it matters

`design@knowledge-architect@development-scope` guarantees knowledge-architect's working only
as far as a project follows what knowledge-architect asks, and `goal@usable-development-methods` has an
adopter find what to do in the documentation. While the five conditions, and the limit of the
guarantee outside them, reach an adopter in eight READMEs alone, an adopter reading the setup skill or another crate's
README cannot tell whether its project is served.

### What would close it

The setup skill and every published crate's README state the five conditions and that nothing is
guaranteed outside them, and every published crate's README the asks; and each text listed above is brought to the asks, a head among them through
design guidance. The seven READMEs that state the conditions today hold a copy of
the goal's list, longer than one sentence: this work states them in each README as one sentence with
its pointer to the goal, as primer / where-knowledge-goes has a restatement converted when a change
edits what it says.
