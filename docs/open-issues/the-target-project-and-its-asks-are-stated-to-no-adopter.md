---
kind: todo
---
# The four conditions of a target project, and that nothing is guaranteed outside them, are stated to no adopter outside seven READMEs

## Summary

`goal@serves-one-kind-of-project` defines a target project by four conditions, says that
knowledge-architect asks more of one, and guarantees knowledge-architect's working only as far as a
project follows what knowledge-architect asks. The setup skill lists the asks, per
`design@agent-skills@asks-stated-in-installed-text`, and says that nothing is guaranteed where one
is not followed; it states neither the four conditions nor that nothing is guaranteed outside them.
Only the READMEs of `model`, `check`, `cli`, `query`, `transcript`, `create` and `testing` among
the published crates state the four conditions, each as a copy of the goal's list. Two texts still
offer what the asks rule out.

## Details

### What

- The setup skill states the asks in `skill@knowledge-architect-setup@asks-of-a-project`, with
  the limit of the guarantee where an ask is not followed, and states neither the four conditions
  nor that nothing is guaranteed outside them.
- The READMEs of the published crates other than `model`, `check`, `cli`, `query`, `transcript`,
  `create` and `testing` state neither the four conditions, nor the asks, nor the limit of the
  guarantee.
- Texts still offer what the asks rule out:
  - the setup skill's case of a project with no Rust, which installs the checker locally, serves no
    target project, since a target project's shipped code is Rust: the owner ruled that such a
    project is no target project and that nothing caters to it, a consumer trying it at its own
    risk, and the pin move no longer gives it a case, while the setup skill's other sections still
    do;
  - `init --vcs none`, per `design@create@init-runs-git-init`, writes a project that is no git
    repository, a state that does not follow the git ask and whose working the goal does not
    guarantee.

### Why it matters

`goal@serves-one-kind-of-project` guarantees knowledge-architect's working only
as far as a project follows what knowledge-architect asks, and `goal@adoption-is-easy` has an
adopter find what to do in the documentation. While the four conditions, and the limit of the
guarantee outside them, reach an adopter in seven READMEs alone, an adopter reading the setup skill or another crate's
README cannot tell whether its project is served.

### What would close it

The setup skill and every published crate's README state the four conditions and that nothing is
guaranteed outside them, and every published crate's README the asks; and each text listed above is brought to the asks, a head among them through
`skill@knowledge-architect-design`. The seven READMEs that state the conditions today hold a copy of
the goal's list, longer than one sentence: this work states them in each README as one sentence with
its pointer to the goal, as `primer@where-knowledge-goes` has a restatement converted when a change
edits what it says.
