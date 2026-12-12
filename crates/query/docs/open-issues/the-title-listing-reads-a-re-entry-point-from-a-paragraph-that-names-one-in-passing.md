---
kind: defect
---
# The title listing reads an issue's re-entry point from the first paragraph that names one in passing, and keeps a bold label it should drop

## Summary

`cargo klarch worklist --titles` writes into `titles.md`, under each issue it does not select, the
issue's re-entry point. Where the issue states it in a paragraph, not a subsection, `re_entry_paragraph` of
`path@query@src/worklist/titles.rs` takes the first paragraph whose text names "re-entry point",
so an issue whose summary names the phrase in passing is listed with its summary, and its real
re-entry point is not printed. A paragraph that opens with the bold label `**Re-entry point:**`
keeps that label, printed after the listing's own `Re-entry point:`.

## Details

### What

Seen in the listing of a record search on the branch that adds `skill@knowledge-architect-bounded-work`,
with `cargo klarch worklist --titles <dir> --seed design@agent-skills@new-or-reshaped-head-needs-design`
and three `--planned` files under `path@knowledge-architect@crates/agent-skills/`:

- `issue@agent-skills@a-deferred-trigger-brings-unrelated-work-into-a-design-at-a-bad-moment` is
  listed with `Re-entry point: The owner reported that deferred issues often bring unrelated work
  into scope at bad moments. …`, its summary's first paragraph, which names "a `design` entry's
  re-entry point" in passing. Its re-entry point is a later paragraph of `### What`, opening
  `Re-entry point: a design discussion under …`, which the listing does not print.
- `issue@agent-skills@a-migration-entry-due-after-the-pin-move-is-delivered-by-no-text` and
  `issue@agent-skills@an-instruction-that-asks-for-a-code-change-may-owe-the-failures-it-can-cause`
  are listed as `Re-entry point: **Re-entry point:** …`.

The cause, read in `re_entry_paragraph`: the paragraph is found by `.find` on the first paragraph
whose text, bold marks removed, contains the phrase; the opening label is then dropped only where
the paragraph's raw text, bold marks kept, opens with `Re-entry point:`, so `**Re-entry point:**`
is not dropped. The function's doc comment weighs a paragraph read in passing as costing "a line
of the listing", which holds where the real point is also printed; here it replaces it.

Ruled out: the entries are well formed; each states its point once, in a paragraph the function
would read if it came first.

### Why it matters

The seed reviewer, `agent@knowledge-architect-seed-reviewer`, judges each issue the search does not
select on its listed title, trigger and re-entry point, with no entry opened, per
`design@agent-skills@seed-review`, so an issue listed with the wrong paragraph as its re-entry point
can be missed as an entry the search would need, which is the failure the listing exists to
prevent.

### What would close it

`re_entry_paragraph` prefers a paragraph that opens, its bold marks removed, with
`Re-entry point:`, and falls back to the first paragraph that names the phrase; it drops the opening
label in either spelling; a test over an issue whose summary names the phrase before its labelled
paragraph, and one over a bold label, each shown to discriminate by a recorded mutation, beside the
claim test `the_title_listing_gives_each_issue_s_trigger_and_re_entry_point_and_each_firing_clause`
in `path@query@src/worklist/tests.rs`; and the two texts that state the rule, the doc comment of
`--titles` in `path@cli@src/cli/mod.rs` and the description in `path@cli@README.md`, brought to it.
