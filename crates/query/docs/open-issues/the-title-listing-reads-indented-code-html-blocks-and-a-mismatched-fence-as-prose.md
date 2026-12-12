---
kind: defect
---
# The title listing reads an indented code block, an HTML block and a fence closed by the wrong mark as prose, so a label inside one can give an issue's re-entry point

## Summary

`marked`, in `path@query@src/worklist/titles.rs`, tells the lines of an issue's body apart for
`worklist --titles`: a fenced line, an ATX heading, or prose. It reads an indented code block and
an HTML block as prose, and it closes a fence on any line opening with three backticks or three
tildes, whatever mark opened it. `re_entry_paragraph` takes the first paragraph that opens with a
re-entry label, so a label written as an example inside one of these blocks is listed as the
issue's re-entry point, ahead of the point the issue states before it. No issue of this repository
holds such a block today.

## Details

### What

Measured by the adversarial reviewer of the branch that made `re_entry_paragraph` prefer a labelled
paragraph, with a probe module calling `re_entry_paragraph` on each body below, through
`cargo x mutate run --patch` in a pool slot. In each body the point the issue states comes first,
`Its re-entry point is the next release.`:

- an indented code block,
  `## Details\n\nIts re-entry point is the next release.\n\nThe listing would print:\n\n    Re-entry point: an example\n`,
  gives `Some("an example")`;
- a `~~~` line inside a fence opened by three backticks,
  ``## Details\n\nIts re-entry point is the next release.\n\n```markdown\n~~~\nRe-entry point: an example\n~~~\n```\n``,
  gives `Some("an example")`: `marked` closes the fence at the first `~~~` and opens a new one at
  the second, where CommonMark closes a fence only with a line of the same mark, at least as long;
- an HTML comment holding blank lines,
  `## Details\n\nIts re-entry point is the next release.\n\n<!--\n\nRe-entry point: draft\n\n-->\n`,
  gives `Some("draft")`.

Before that branch, `re_entry_paragraph` took the first paragraph naming the phrase, so the second
and third bodies gave the stated point, measured with the old function in the same probe; the
first was not run on the old code.

Ruled out: a defect of the label rule itself. Each body's label line is a paragraph only because
`marked` reads its block as prose. `subsection` and `firing_clause` read the same `marked`, so a
heading or a `**Fires when:**` line inside such a block is read as one too; not established by a
run.

Not present in this repository: `grep -rn -E '^ {4,}(\*\*)?(The )?[Rr]e-entry point'` and
`grep -rln '<!--'` over every `open-issues/` directory returned no file but this entry, at the branch's tip.

### Why it matters

The seed reviewer judges each issue the search does not select on its listed re-entry point, with
no entry opened, per `design@agent-skills@seed-review`, so an example listed as the point can hide
the issue's real re-entry from the search. An issue about the listing or the issue format is where
such an example would be written.

### What would close it

`marked` reads an indented code block, outside a paragraph, and an HTML block as fenced lines, and
closes a fence only on a line of the mark that opened it, at least as long, as CommonMark does; with
a test of `re_entry_paragraph` over each of the three bodies above, each shown to discriminate by a
recorded mutation.
