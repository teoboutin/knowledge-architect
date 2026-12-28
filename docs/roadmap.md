# Roadmap

Use this list to choose what to tackle next. Explain why an item matters
and why it belongs ahead of another when the order affects the choice.
Update it as priorities emerge. Propose changes to explicit owner
priorities for discussion.

## Priorities and experiments

The owner released 0.13 with limited trials of how agents behave, to "fine
tune the instructions over the next version". The numbered
items below can show what to change in them.

1. Try `klarch search --change` on the first draft of our own changes, and count what it finds, per `issue@query@does-a-list-of-affected-places-help`.
   Then return to `issue@knowledge@which-relations-should-guide-knowledge-selection` with what the reviewers still miss.
   Then try the Assessment method on a few subjects at a time. Prune obsolete claims,
   investigate the remainder and iterate on both the record and the method.
2. Exercise the new methods on real work. The owner suggested a Claude
   implementation of the remaining `work@history-commands` work, which
   they start themselves in a fresh session,
   and a separate Codex design discussion about
   `issue@knowledge@the-documents-do-not-render-as-a-site`.
   These offer different tests of judgement and independent review.
   A smoke test before the assessment can help identify what to examine.
3. Use the resulting experience to compare lighter exploration with whole
   register review. Look at missed dependencies, false leads and cost, and at what `klarch search` changes.
   See `design@query@search-ranks-by-words`.

## Unordered

- Look again at the methods that were not gathered by subject, per `design@methodology@methods-gathered-by-subject`. Assessment and Setup wait until they have been used. Plan got
  small repairs and is still partly scattered.
- Judge the lists of what could leave the methods, in `issue@methodology@passages-that-say-the-same-thing-twice`, one passage at a time. Design is done except for its two dialogues, and Record, Investigate, Review, Plan, Implement and Author are done. Look at the wording of each method in the same pass, per `issue@methodology@advice-that-was-meant-as-an-instruction`. That remains for Assessment, then for Investigate, and last for Contribute and Setup. Record, Review, Implement and Author are done, and Plan except for when to write one. The wording of Design waits for `issue@methodology@does-the-design-exchange-work`.
- `issue@knowledge@entries-that-tell-changes`, after some weeks of use, to see whether the instructions help. Two files could still get a pass of their own.
- `issue@methodology@a-page-can-outgrow-one-read`, after the next release
- `issue@methodology@does-the-design-exchange-work`. The owner wants a discussion first, before any investigation or redesign.
- `issue@methodology@report-what-a-piece-of-work-recorded`, also for that discussion
- `issue@methodology@advice-that-was-meant-as-an-instruction`
- `issue@methodology@do-agents-read-the-references-now`, after some weeks of use
- `issue@gates@rework-how-the-gates-are-started`. The owner has other
  ideas to describe first.
- `issue@mutate@a-list-of-mutations-runs-as-a-loop-of-the-session`
- `issue@model@the-walk-does-not-report-what-the-per-clone-exclude-file-removes`
- `issue@mutate@a-mutation-of-several-files`
- `issue@knowledge-architect@our-record-holds-statements-that-teach-nothing`
