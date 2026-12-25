# Roadmap

Use this list to choose what to tackle next. Explain why an item matters
and why it belongs ahead of another when the order affects the choice.
Update it as priorities emerge. Propose changes to explicit owner
priorities for discussion.

## Priorities and experiments

The owner released 0.13 with limited trials of how agents behave, to "fine
tune the instructions over the next version". The numbered
items below can show what to change in them.

1. Investigate `issue@knowledge@which-relations-should-guide-knowledge-selection`.
   Use real misses to decide what an explicit relationship should mean.
   Then try the Assessment method on a few subjects at a time. Prune obsolete claims,
   investigate the remainder and iterate on both the record and the method.
2. Exercise the new methods on real work. The owner suggested a Claude
   implementation of the remaining `work@history-commands` work
   and a separate Codex design discussion about
   `issue@knowledge@the-documents-do-not-render-as-a-site`.
   These offer different tests of judgement and independent review.
   A smoke test before the assessment can help identify what to examine.
3. Use the resulting experience to compare lighter exploration with whole
   register review. Look at missed dependencies, false leads and cost
   before investing in ranking or semantic search.

## Unordered

- `issue@gates@rework-how-the-gates-are-started`. The owner intends this for the
  version after 0.13 and has other ideas to describe first.
- `issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session`
- `issue@model@the-scanner-s-reading-of-spans-and-headings-on-one-branch`
- `issue@model@the-ignore-questions-of-the-walk-on-one-branch`
- `issue@mutate@a-mutation-of-several-files`
- `issue@knowledge@validate-record-for-exploration`, on a branch of its own.
  Lookups already refuse a record that could not be read in full. What is
  left concerns citations and paths that lead nowhere, which the checker
  reports, so it need not hold up a release. Reassess if a supported
  migration needs semantic exploration before the record can be repaired.
- The pass over our own record for statements that teach nothing, the last
  item under "What comes after?" in `work@record-migration`. The owner agreed
  to it for after another project's migration, which is finished. The comments
  of our code are done.
