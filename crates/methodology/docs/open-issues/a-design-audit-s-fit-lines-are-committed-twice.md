---
kind: design
---
# A design audit's fit lines are committed twice, whole in its commit's message and as a file of the same commit

## Summary

Does the audit need to repeat fit lines in both the commit message and the file?

The examples below concern the old installation. References in excerpts are paraphrased.
For exact wording see this filename in the former agent-skills issue register before migration.

Point 2 of working a slice commits a design audit's fit lines whole in the audit commit's message
and again as `search/design-audit-<n>.txt` in the same commit. Two slices of this repository
measured about 300 lines in each copy. Each copy has a reader the other lacks, so neither is
needless outright, and no measurement shows which reader the record needs; each fix changes the
words of a head.

## Details

### What

The instruction, skill “knowledge-architect-plan-execution / working-a-slice”, point 2: "The audit's record
is `fit-lines.md`, whole, the line of each entry given a verdict other than `unrelated`: in the
message of the audit's commit, or, where the audit applies nothing in place, in the message of the
slice's first commit; and, in that same commit, copied as `search/design-audit-<n>.txt` beside the
audited `README.md`". Its heads: decision “design-audit-checks-fit”, "`fit-lines.md` is
the audit's record, in its commit message, and copied in the same commit as
`search/design-audit-<n>.txt` [...] so the record of the audit stays in the plan document while it
exists", and decision “search-record-kept-per-occasion”. The commits that added the file
copy and numbered it, "[agent-skills] The installed text for plan documents as directories" and
"[agent-skills] A design discussion's committed transcript ends at the owner's word on its last
convergence checkpoint, one file per discussion, and is pushed with no word of the owner", weigh no
rival of one copy.

Instances:

- the first slice of the per-crate changelogs, 2026-11-26: 294 lines in the audit commit's message
  and the same 294 lines in `search/design-audit-1.txt`, read again by every reviewer that read the
  range's messages (W2 of 2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow). Its
  proposal: the file alone, the message naming it; one instruction narrowed, none added;
- the third slice of the per-crate changelogs, 2026-11-27: 313 lines in each copy, read by every
  later `cargo klarch commits` run over the branch; no proposal until it is measured whether a
  session reads the message copy while the file exists (W3 of
  2026-11-27-knowledge-architect-changelog-checks-slice-klarch-workflow).

What each copy serves, read in the text and the checker:

- the file: the record beside the audited `README.md` while the plan document exists, per the head;
  the walk never parses a `.txt` file of a plan's `search/`, per
  decision “plan-commits-the-generated-lines”, so its lines never break as the record
  changes;
- the message: what point 2's "Earlier audits are found with `git log --grep='design audit'`"
  finds, the record once the plan document has left the tree, and references that
  `cargo klarch commits` judges against the commit's tree. That judgement is also a cost of the
  message copy: a fit line that cites an entry the slice's own work removed earlier, or one that
  main renames or closes before the merge, fails `commits`, and each such line was rewritten by hand
  or by a reword (C4 of 2026-11-27-knowledge-architect-cargo-reader-slice-klarch-workflow, and C2 of
  2026-12-06-knowledge-architect-history-slice-1-klarch-workflow, three failures over three rebases
  in a message of 310 fit lines).

The rivals:

1. the file alone, the message naming its path: after the plan leaves, the lines stay reachable by
   `git show <commit>:<path>`, while a `git log --grep` on an entry's slug no longer finds the
   audits that judged it, and no check reads the lines' references;
2. the message alone: the copy beside the `README.md` is lost while the plan exists;
3. a check under `cargo klarch commits` that a message carrying the lines matches the committed
   file, with a command that prints the lines framed for a message, which C1 of
   2026-11-26-knowledge-architect-citation-free-slice-klarch-workflow proposes after its session
   appended the file to the message with `cat`; rival 1 or 2 makes it needless;
4. no change: about 300 lines read twice per audit.

The suspected mechanism, in one sentence: two homes for one record, each written for a reader of a
different period, with no measurement of either reader.

Not established: whether any session reads the message copy while the file exists, or the file
once the plan document has left.

Re-entry point: a design discussion under skill “knowledge-architect-design”, raised when work next
changes the record of a design audit in point 2 of working a slice or in
decision “design-audit-checks-fit”, or earlier on the owner's word.

### Why it matters

Every design audit of every slice pays the second copy, and each later run of `cargo klarch commits`
and each reviewer of the range reads it, against the efficiency `goal@agents-get-a-complete-workflow`
asks of the workflow. Dropping a copy without the measurement can lose the reader that copy served.

### What would close it

A decision among the rivals, recorded in decision “design-audit-checks-fit” and point 2
of working a slice, or a ruling that both copies stay, with the reader each one serves stated in the
head.
