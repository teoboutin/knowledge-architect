---
kind: defect
---
# A bare link target ends at its first closing parenthesis, so a link to a file whose name holds one is read as a link to another file

## Summary

`MD_LINK` in `path@model@src/scan.rs` reads the bare target of an inline link, `[text](target)`, up
to its first `)`. CommonMark admits balanced parentheses in a bare destination, so
`[a](a(b).rs)` links to `a(b).rs` when rendered and is read here as a link to `a(b`, which the check
reports as a file that does not exist. The angle-bracketed form, `[a](<a(b).rs>)`, is read whole.

## Details

### What

Reproduced by the adversarial reviewer of the branch that gave the refusal of a `path` reference at
a plan a relative-link clause, over a copy of the `dirhome` mock with the file
`docs/plans/milestones/a-milestone/harvested/a-landed-step/a(b).rs`: the line
`[harvested/a-landed-step/a(b).rs](harvested/a-landed-step/a(b).rs)` in the milestone's `README.md`
gave the finding "`harvested/a-landed-step/a(b` does not exist", and the same link with the target
in angle brackets gave none.

The pattern's bare branch is `([^)\s<]+)`, and it is followed by an optional title, of which one
form is in parentheses, `(A title)`, so the first `)` ends the target. Not established: how often a
file name the walk holds carries a parenthesis; the layout check refuses one inside a spec's
directory, so the case met was under a milestone's `harvested/`.

The repair the resolver writes for a `path` reference at a plan names the link in angle brackets
where the relative path holds a parenthesis, so that clause leads to a form this reader reads.

### Why it matters

A link a renderer follows to an existing file is reported as dangling, and the repair the finding
names, "repair the pointer, or delete it", sends the writer away from a correct link, against
`goal@documentation-stays-consistent`.

### What would close it

`MD_LINK` reads a bare target with balanced parentheses as CommonMark does, with a test in
`path@model@src/scan.rs` over `[t](a(b).rs)` and `[t](a.md (A title))`, shown to discriminate by
`cargo x mutate`.
