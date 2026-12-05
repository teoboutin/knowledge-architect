---
kind: design
---
# A thread that rewrites an existing head under that head's slug meets no rule for its own slug

## Summary

`design@agent-skills@thread-slug-is-entry-id` gives a thread's slug to the entry of one of its
decisions, unless the slug misleads about that decision. It says nothing of a thread whose decisions
all rewrite existing heads in place, each keeping its own slug: the thread's slug then names no
entry, and the head's only exception, a slug that misleads, does not cover that case.

## Details

### What

The head says that when a thread is approved, "the entry of one of them ends with the same slug,
except in the case below", the case below being a thread slug that misleads about the decision as
approved. The installed text says the same, in
`skill@knowledge-architect-decision-recording@head-shape`: "the thread's name is the slug of the
entry of one of its decisions, unless that name misleads about the decision as approved".

The instances, two threads of the spec on permanent worktree slots, whose harvest row, and the
message of the commit that harvests it, state each mapping:

- the thread #slot-as-scratch-worktree restates
  `design@knowledge-architect@scratch-worktree-outside-git-rules` in place and amends
  `principle@a-tool-s-writes-lose-nothing-the-project-wrote` in place, each keeping its slug:
  `#slot-as-scratch-worktree → scratch-worktree-outside-git-rules,
  a-tool-s-writes-lose-nothing-the-project-wrote`;
- the thread #writer-copy-count rewrites
  `design@knowledge-architect@a-copy-of-the-writer-per-crate` in place, keeping its slug:
  `#writer-copy-count → a-copy-of-the-writer-per-crate`.

No entry takes either thread's slug. The thread's slug does not mislead about the rewritten
decision, so the head's exception does not apply, and the rule's main case, an entry ending with
the thread's slug, would give the rewritten head a second slug or rename a head every citation
names. The spec's harvest keeps the incumbents' slugs, since
`skill@knowledge-architect-decision-recording@reversal-check` keeps a slug "only where it still
names the same decision", and states the mapping; that reading is the spec's, not the head's.

The suspected mechanism, in one sentence: the head was argued for a thread that creates an entry,
and a thread that only rewrites recorded heads in place was not weighed.

The shapes:

- a second exception in the head and in the installed text: a thread whose decisions rewrite
  existing heads in place gives its slug to no entry, and the mapping names the rewritten heads;
- the thread's slug required to be the incumbent's slug when the thread opens, so the rule's main
  case holds; a thread is minted before its outcome is known, as the head argues against renaming
  during the discussion, so this loses on the same ground;
- no change, the mapping alone reaching the rewritten heads through `git log --grep`.

Re-entry point: the next discussion under `skill@knowledge-architect-design` that opens a thread
on an existing head, or the next change to `design@agent-skills@thread-slug-is-entry-id`.

### Why it matters

A session harvesting such a thread meets a rule that orders the thread's slug onto an entry and an
exception that does not apply, so it either renames a head every citation names, against
`skill@knowledge-architect-decision-recording@reversal-check`, or departs from
`design@agent-skills@thread-slug-is-entry-id` with no stated ground. It strains
`goal@agents-work-without-drift`.

### What would close it

The discussion picks a shape, and the head and
`skill@knowledge-architect-decision-recording@head-shape` state the case; or it keeps the head and
states why the mapping alone suffices.
