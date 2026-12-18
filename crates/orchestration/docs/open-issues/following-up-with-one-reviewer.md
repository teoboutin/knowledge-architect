---
kind: question
---
# How can a session follow up with one reviewer after the branch moves?

## Summary

Revisit review continuation when redesigning workers and evidence. Separate
clarification of an earlier finding, completion of an interrupted assessment
and judgement of a repair. Decide which can reuse a worker session, which
evidence each needs and what each establishes about a particular revision.

## Details

### What

During Stage I of `milestone@plans@project-foundations` a consistency
reviewer could inspect files and the combined patch but lacked Git access
to verify individual commits. It returned useful findings and a coverage
gap. After repairs, attempting to answer the pending question with
`resume` failed because the scope had changed. A separate reader with Git
access inspected the history. The owner suggested more flexible continuation
and the ability to ask one reviewer for clarification.

The exact comparison in `design@orchestration@verification-pass` protects
the meaning of completed checks. The snapshot in
`design@orchestration@review-scope` includes the baseline tip, commit
identities and messages. Even identical final files can tell different
stories about what happened.

### Why it matters

A reader who asks which observation supported a finding may only need the
original evidence. Repeating unrelated work costs time and paid calls. A
reviewer checking a repair needs the change and enough context to notice
new effects, including effects beyond the original assignment. Resuming
the original conversation can help recover reasoning and also anchor the
reader to an earlier interpretation.

### What would close it

Decide each case against a real review. Try asking one reviewer to show a
counterexample after a reword, finishing an interrupted assignment on its
pinned commit, and examining a repair that changes a premise outside its
diff. Consider explicit selection by assignment and attempt, a follow-up
linked to the original report with the current revision identified where
relevant, and a fresh reader with the original evidence if the provider
session is unavailable. Make additional paid launches deliberate.

For each supported case demonstrate which question was answered, which
inputs the reader actually examined and what still needs independent
review. A clarification alone cannot certify later code. Preserve the
earlier finding even when a follow-up overturns it.
