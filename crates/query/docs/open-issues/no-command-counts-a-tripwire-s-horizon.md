---
kind: todo
---
# No command counts a tripwire's horizon

## Summary

The standing-state reviewer at every merge, and the tripwire auditor at every pass, count each
tripwire's horizon by hand: `git log -S` on its `Watches until` line for the commit that wrote it,
then a count of the occasions since. The occasions take a few fixed shapes, which a command could
count.

## Details

### What

Instances:

- the retrospective of the session that reduced the grounding's reading, 2026-10-25: the
  standing-state reviewer counted 41 tripwires so;
- C2 and W1 of the retrospective of the session that edited the primer's section on something met
  outside the task, 2026-10-29: the same count by hand, done first in a shallow clone, where the
  commits that wrote the lines were absent; the reviewer cloned again, and the full count found a
  horizon passing at the merge, ten commits changing the primer's source. In a clone of depth 3,
  `git log -S` on a `Watches until` line names the clone's boundary commit, so a count there comes
  out too low, with no error;
- C1 of the workflow file of the retrospective of the release of 0.9.0, 2026-11-01: the
  standing-state reviewer counted the horizons of 37 tripwires by hand, and one had passed. One
  horizon's wording admitted two counts, and the reviewer counted it both ways;
- C3 of the workflow file of the retrospective of the intake of forty files, 2026-11-07: the
  standing-state reviewer counted eleven horizons at two of three occasions, where a checking
  subagent counted nine, and two at one of three; the session relayed eleven without recounting, into two commit messages that
  reached the main branch, and a recount after the merge, by `git blame` and
  `git log --diff-filter=A`, gave nine;
- C1 of the workflow file of the retrospective of the release of 0.10.0, 2026-11-12: the
  standing-state reviewer counted every horizon by hand, with `git log -S` on its line,
  `git tag --contains` on the commit that search found, and a relocation commit excluded by hand.
- C3 of the workflow file of the retrospective of the session on owner rulings and title rules,
  2026-11-22: the standing-state reviewers of two branches counted every horizon with hand-written
  loops over `git rev-list`; the file reports one horizon countable only with GitHub's pull-request
  data, where the horizon of the tripwire of agent-skills on a decision taken on the bounded path, since
  removed with its decision, counted by release tags.
- W2 and C3 of the workflow file of thaum's slice on announced costs, 2026-11-26, checker 0.10.0:
  at the deletion of the slice's spec an agent decided whether five horizons, "the tenth plan
  document deleted", had passed, counting plan-document deletions by reading `git log`; a reviewer
  gave a second count, 8 against 9, since whether a milestone's README and its slice specs, and the
  generated indexes, count as one plan document was read two ways. Two agents each counted by hand
  19 commits touching a path for another horizon, each taking the other's count again.
- C3 of the workflow file of thaum's slice on casting modes, 2026-11-26, checker 0.10.0: the
  standing-state reviewer wrote a shell script and a Python helper to count, for each of 89
  tripwires, the occasions since the commit that wrote its line, and met one horizon, "the
  validation of X, `f` in file F", that reads as changes to `f` whole or to X's part of it. The
  file proposes a command that lists, per tripwire, the commits since its line was written that
  touch each path its horizon names.
- C6 of the workflow file of thaum's session on cost parts, 2026-11-27, checker 0.10.0: the
  standing-state reviewer counted by reading `git log`, found two horizons passing at that merge,
  and had to define a relocation commit to do it.
- the standing answer on work done by script or by hand of the workflow file of the retrospective
  of the release of 0.11.0, 2026-12-01: the session counted a tripwire's horizon in release tags
  with `git blame` of its line and `git tag --contains`.

The shapes, per `skill@knowledge-architect-issue-tracking@tripwire-entry`: commits on the main
branch that change a named path or the guarded head's text, release tags, audit reports of an axis,
plan documents deleted at their landing, a relocation, a commit whose added lines are exactly the
lines it removes, counting as none; a horizon in free words stays the reviewer's to count.
`design@check@tripwire-horizon-unchecked` keeps the line out of the checks, which no goal ranks: the
owner's ranking; it does not say whether a command that only counts, and judges nothing, is
covered.

### Why it matters

The count follows from the tree and the history with no judgement, per
`goal@tasks-a-tool-does-better-are-the-tool-s`, and is repeated over every tripwire at
every merge.

### What would close it

A discussion that settles whether a counting command stands against
`design@check@tripwire-horizon-unchecked`, then either the command, printing per tripwire the writing
commit and the occasions of each shape it recognises, less the relocations, and refusing to count
in a shallow clone; or this entry closed on that head.
