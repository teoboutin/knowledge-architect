---
kind: design
---
# A record of a deliberation has no admitted form for an entry another branch renamed or closed before the merge

## Summary

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

primer “where-knowledge-goes” lets a record of a deliberation name by its bare slug an entry that
the work it records removes, renames or is still to create. A commit message or a plan written
before another branch's merge often cites an entry that branch then renames, splits or closes;
after the rebase `cargo klarch commits` refuses the reference, since neither the commit's tree nor
its first parent's holds the entry, and no form the primer admits fits. Sessions write the entry in
words, which the closed set of plain-text exceptions refuses, or a successor's reference, which
misstates what the older commit planned. The finding names neither the case nor a form.

## Details

### What

The texts, on main at `v0.11.0-412`:

- file “content/PRIMER.md”: "A record of a deliberation ... names by its bare slug in
  backticks an entry that the work it records removes, renames or is still to create ... Either
  takes that form only where its tree does not hold the entry or the skill, nor, for a commit
  message, its first parent's". A renamed entry's old slug carries its new reference beside it.
- The finding of `commits` on such a reference: the entry is referenced and its Component defines
  none, with two repairs, define it in the Component's open-issues home or repair the reference.

Instances, from received workflow files of this repository:

- 2026-12-05-knowledge-architect-history-milestone-plan-klarch-workflow, W1 and C2, at
  `v0.11.0-116`: the plan cited a head that another plan's work, merged first, split into two; the
  plan's work does not remove it, so the admission did not cover it. After the rebase, 8 of the 10
  commits failed the per-commit gate on 4 stale forms; a fold could not apply, later commits editing
  the same lines, and the session ran a tree filter and a message filter with
  `git filter-branch`, then a range-diff.
- 2026-12-05-knowledge-architect-split-reach-rule-klarch-workflow, W1 and C1, at `v0.11.0-169`:
  the bounded path's message carried the record search's generated lines, citing three issue
  entries; another branch closed them before the merge; after the rebase `commits` refused the
  three references. The session found by `git log --diff-filter=D` which commit deleted each, read
  each title from the parent tree, and rewrote the lines in words, "closed on the main branch after
  the search", with a message filter.
- 2026-12-06-knowledge-architect-history-slice-1-klarch-workflow, C2, at `v0.11.0-182`: a design
  audit's message carried 310 fit lines, 309 with a reference; three rebases each failed one: a
  head renamed, repaired with the new slug and the old one beside it; an issue closed in favour of a
  milestone, named in words beside the milestone's citation; an issue closed by a commit, named in
  words beside the closing commit's subject. Each repair was a `cargo klarch history reword`.

Suspected mechanism, in one sentence: the admitted case assumes only the recorded work changes the
record between a record's writing and its merge, while a rebase onto a moved main brings every
change of other branches under it.

The shapes proposed, each crossing a recorded decision:

- drop the clause "that the work it records removes, renames or is still to create" and keep the
  tree condition alone (the milestone plan's W1); widens the exception to any absent entry;
- add the case "or that the main branch removed after the record was written" (the split reach
  rule's W1); widens the closed set by one member;
- `commits` names the commit that deleted the entry and offers the bare slug, a `--fix` perhaps
  (the split reach rule's C1); reads history before the branch's base, and a fix rewriting a
  message touches git;
- the finding names the case, `cargo klarch history reword` and the admitted forms (the history
  slice's C2); reads no history.

A shape in checked forms only: the successor reference beside the old slug, which the primer gives
a rename, extended to a closure as the closing commit's subject or the plan that took the entry.

The decisions in the way: `design@knowledge-architect@plain-text-is-no-repair`, whose set of exceptions is closed
and changes only as a change of the principle; decision “plain-text-exceptions”;
`design@check@backticked-bare-id`; `design@knowledge-architect@no-history-beyond-the-branch`;
`design@check@safe-fix-definition`.

Re-entry point: the next change to decision “plain-text-exceptions” or to the finding of
`commits` on an unresolved reference, or the next retrospective that meets the case again. A further
instance is added here, and reopens nothing by itself.

### Why it matters

Each rebase onto a moved main costs a history edit per failing message and, without an admitted
form, ends in words nothing checks, against `design@knowledge-architect@plain-text-is-no-repair`, or in a reference
that misstates the older commit, against `design@model@what-the-model-represents`, under
which a reference says what it names with one reading. Five occurrences in three branches.

### What would close it

A decision under skill “knowledge-architect-design” on the form a record of a deliberation gives an
entry another branch removed or renamed under it, and on what the finding of `commits` names for
it, written in the primer, in decision “plain-text-exceptions” or the principle, and in
the checker's finding with a test over a mock history; or a ruling that the present forms stay, with
the reason.
