---
kind: todo
---
# A thread's slug is still tied to an entry's slug, after a thread stopped mapping to one decision

## Summary

`design@agent-skills@thread-slug-is-entry-id` gives a thread's slug to the entry of one of its
decisions. Since `design@agent-skills@thread-yields-its-decisions-at-closure`, a thread is a shape
that can carry several decisions, so its slug names the whole shape, and the decision that inherits
it gets a slug naming more than itself. The two slugs are unrelated: an entry's slug is chosen from
the written entry, aligned with its title, which states its decision, and it matches the thread's
slug only where that happens to fit. The head is to be removed, with every instruction that exists
because of it, and the record swept for other texts the change to several decisions per thread left
unchanged.

## Details

### What

The change that let a thread carry several decisions, the commit "[agent-skills] A thread's closure
lists the decisions it carries, and the review judges a head's decisions whole", rewrote
`design@agent-skills@thread-slug-is-entry-id` in place, "one thread to several entries", and kept
its rule that the thread's slug goes to one decision's entry. The rival it defeated was splitting a
thread into one thread per decision; the rival "the two slugs are unrelated" is in no part of its
record.

The texts that deliver the rule:

- `path@agent-skills@fragments/head-shape.md`, its paragraph "When the decision comes from a thread
  of a design discussion, the thread's name is the slug of the entry of one of its decisions", with
  its `%%` line;
- `path@agent-skills@content/skills/design/SKILL.md`, the `%%` line of its naming paragraph, and the
  collision check of a thread's slug against the Component's entries, whose reason is that "a thread
  that loses may become a `rejected` entry under its own name";
- the mentions at `register@query@design` (the paragraph on `id`) and in
  `issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check`.

`cargo klarch id` itself stays: the fragment head-shape.md has an entry's slug checked for a
collision with it when the entry is written. The paragraph of `register@query@design` on `id` is
reworded, not removed: it cites the thread rule as one reason the command exists.

Instances, in the review of the plan document of `milestone@plans@consumer-interface`, before its
repair: a head planned under the rule thread's slug for three decisions, and the slug of the thread
on the record given to a head that lists this repository's crates, a decision the slug does not
name. Suspected, not traced: the review findings of bundled heads and misleading slugs in other
recent work have the same cause.

### Why it matters

A slug inherited from a thread pulls the writer toward putting the whole shape under one head,
against `design@agent-skills@one-decision-per-head`, or names a narrower decision with a broader
slug, against `design@agent-skills@title-misleads-bar`; each is found only by a review, after the
head is written. It threatens `goal@agents-work-without-drift`.

### What would close it

One branch, under `skill@knowledge-architect-design` and
`skill@knowledge-architect-decision-recording`:

1. remove `design@agent-skills@thread-slug-is-entry-id`, judged by the recording tests for a
   `rejected` entry, and every instruction that exists because of it, listed above, with their
   installed copies and a Migration entry;
2. before item 1 removes the head, judge on a reason of its own each of two rules that live today
   in `design@agent-skills@thread-slug-is-entry-id` and under the `%%` lines that cite it: the rule
   that a thread is named by what it would decide, in the head's body in the agent-skills design
   subdocument what-earns-a-record.md and in the "Naming." paragraph of the design skill's source;
   and the mapping `#<thread> → <slug>, …`, in the head's body and in
   `path@agent-skills@fragments/head-shape.md`; each kept is given its own ground and home, and each
   that has none leaves with the head;
3. close `issue@agent-skills@a-thread-that-rewrites-a-head-under-its-slug-has-no-rule-for-its-own-slug`,
   whose question the removal leaves without object;
4. sweep the design homes and the installed sources for other texts that still treat a thread as one
   decision, starting from the texts the commit named above changed and the heads they cite, then
   by a grep for "the thread's decision", a singular "nearest rival" of a thread, and "the thread's
   slug", and repair or route each.
