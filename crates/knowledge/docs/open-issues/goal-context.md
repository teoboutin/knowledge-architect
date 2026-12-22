---
kind: task
---
# Make shared commitments visible to readers of goals

Before the next release, address the missing context in individual
goal lookups and decide how to help agents discover goals on arrival
and read the full commitments when making project decisions.

## What readers can miss

Compare `cargo klarch show goal@targeted-mutation-testing` with the
group introduction in docs/goals.md. The entry alone omits the
promise of use without adopting the documentation model or workflow.
`cargo klarch show register@goal` lists titles and locations but omits
both that qualification and the opening priorities. Neither omission
requires truncation. See `design@knowledge@reading-in-context` for
the agreed direction on individual lookups.

## Questions to settle

- Should the register inventory include the opening and group
  introductions in reading order? Compare finding one entry quickly
  with discovering conditions that govern several.
- Investigation already directs agents to read the goal files in
  full for project decisions. Would recommending that route more
  prominently at entry help? Compare actual delivery through direct
  reads and shell commands, including split registers. See
  `grounding@methodology@handbook-file-reads` for earlier measurements
  on handbook text. Tool limits vary.
- Would generating a list of goal titles in AGENTS.md help agents
  recognise relevant goals before they think to look? Weigh the
  recurring cost against missed commitments. Try a goal whose title
  hides a decisive qualification. Keep discovery distinct from reading
  enough to act.

Check the result with a goal outside any group too. A reader must
not inherit an unrelated group's conditions.
