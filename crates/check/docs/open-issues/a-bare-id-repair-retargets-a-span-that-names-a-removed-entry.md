---
kind: design
---
# The repair of a bare id names only the live entry, where the span names an entry the work removed

## Summary

A backticked span that is exactly an id the entity table defines is a finding whose repair is to
write that entity's reference. Where the span stands in a record of a deliberation naming, by its
bare slug, an entry the work removed, and a live entity shares the id, the repair tells the writer
to retarget the sentence to the live entity, which
`skill@knowledge-architect-decision-recording@reversal-check` forbids. The finding names one cause
where two need different repairs.

## Details

### What

`primer@where-knowledge-goes` lets a record of a deliberation, a plan document, a committed file
that leaves once its outcomes are carried out, or a commit message, name by its bare slug in
backticks an entry that the work it records removes, "only where its tree does not hold the entry".
Where the tree defines the same id for another entity, the lint of `design@check@backticked-bare-id`
reports the span, and `id_finding` in `path@check@src/check/references.rs`, for an id one entity
defines, gives the repair "write" followed by that entity's reference, and nothing else. The
primer's other form, a rewritten sentence naming the removed entry in words with its successor's
reference beside it, is not named.

Instance: C1 of the workflow file of the retrospective of slice 3 of an adopting project's
milestone, 2026-12-04-ventus-backend-protocol-slice-3-klarch-workflow, on knowledge-architect
0.11.0. A harvest removed a design head whose id was the id of the thread that produced it, then the
rule of the design skill's naming paragraph ("a decided thread whose decision earns a design entry
gives that entry its slug"). The plan documents named the removed head by its bare slug; the session
followed the repair, retargeted 15 sentences and one quotation to the thread, and two review axes
caught the retargeting. The repair named the head in words, with its successor's reference beside
it; each of the 16 rewrites was a script.

Since the commit "[agent-skills, query, knowledge-architect] The repairs of the review before the
merge: no tie between a thread's slug and an entry's has its own head, and every new slug is checked
with `id`", no rule gives a thread's slug to an entry, per
`design@agent-skills@entry-slug-unrelated-to-its-thread`, so the case no longer arises by rule. It
still arises: `klarch id` leaves to its reader which collision matters, per
`design@query@id-lookup-command`, a new design entry is refused only for a collision with a design
or a `rejected` entry of its Component, per
`design@agent-skills@new-slug-refused-by-design-or-rejected-entry`, so it can take a thread's id,
and the heads and plans written before that commit keep their shared ids.

Ruled out: the difference the same session measured, the bare slug accepted inside a quotation and
refused outside one, is `design@check@quotation-read-by-no-id-lint`, by design.

Suspected mechanism, in one sentence: a writer follows the repair a finding names, and this
finding names the reference of the only entity that holds the id now.

Re-entry point: the next change to `design@check@backticked-bare-id` or to the text of the repair
that `id_finding` names, or a second instance in a received retrospective file.

### Why it matters

`principle@finding-names-the-repair` asks a finding to name each cause with its repair "when several
causes can produce the finding and each needs a different repair";
`design@check@backticked-bare-id`, "Its repair is the entry's reference", argues no departure from
it. A writer who follows the repair makes a sentence about a removed entry false, against
`goal@documentation-has-a-structure-and-a-model`.

### What would close it

A discussion under `skill@knowledge-architect-design` that picks one of these, through the reversal
check of `design@check@backticked-bare-id`, and then its build:

- every bare-id finding with one form also names the rewrite in words for an entry the work
  removed, a clause added to the common case;
- that clause only where the span stands in a record of a deliberation, the one place the primer
  admits a bare slug;
- a checked form for a removed entry, which resolves against the history, against
  `design@model@one-entity-table`, a new argument needed;

or records why the repair stays as it is.
