---
kind: defect
---
# A bare link target's backslash escapes, a `<` inside it and a title holding `(` are read unlike CommonMark

## Summary

`MD_LINK` reads three shapes of an inline link otherwise than CommonMark 0.31.2 does: a backslash
escape in a bare target is kept as written, a `<` anywhere in a bare target stops the link, and a
parenthesised title holding `(` is admitted. The link check then reports a link CommonMark resolves,
or reads a link where CommonMark reads none.

## Details

### What

`MD_LINK` in `path@model@src/scan.rs`, named in prose per
`issue@model@a-rust-item-named-in-prose-has-no-checked-form`. CommonMark 0.31.2, section "Links",
says a bare link destination "does not start with `<`" and "includes parentheses only if (a) they
are backslash-escaped or (b) they are part of a balanced pair of unescaped parentheses". Each line
below was compared by an adversarial reviewer with pulldown-cmark 0.13.4, the version in the
lockfile:

| line | CommonMark reads | the scanner records |
| --- | --- | --- |
| `[t](a\).md)` | a link to `a).md` | a link to `a\` |
| `[t](a\(b.md)` | a link to `a(b.md` | a link to `a\(b.md` |
| `[t](a<b.md)` | a link to `a<b.md` | no link |
| `[t](a(b).md (x(y)))` | no link | a link to `a(b).md` |

The first two give a finding that a file does not exist where the file CommonMark names may exist.
The third leaves a link unchecked. The fourth reads a link that a renderer shows as text. Reproduce
each with a unit test over the scan's `links`, as `a_bare_link_target_holds_balanced_parentheses`
in `path@model@src/scan/tests.rs` does.

### Why it matters

The link check reports a broken link that is not broken, or skips one that is, against
`goal@documentation-stays-consistent`. A path holding these characters can be given in angle
brackets, which the scanner reads whole, so each case has a repair a writer can apply once the
finding names it; the third gives no finding to name it.

### What would close it

`MD_LINK`, or a scanner of the link destination in its place, reading the four lines as CommonMark
does, with the four lines added to the test.
