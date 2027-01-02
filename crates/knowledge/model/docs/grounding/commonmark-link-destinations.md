# CommonMark's link destinations

Read in the CommonMark specification, version 0.31.2, at <https://spec.commonmark.org/0.31.2/>,
section 6.3, "Links". pulldown-cmark applies it to the links we check. The model needs it itself
where it proposes a link to a file whose name holds parentheses.
It is read again at that source, or at the version the specification has reached.

## What can appear in an unbracketed destination `subject:parentheses-in-a-commonmark-link-destination`

### What a bare destination holds

The specification: a link destination is either a sequence between `<` and `>`, or "a nonempty
sequence of characters that does not start with `<`, does not include ASCII control characters or
space character, and includes parentheses only if (a) they are backslash-escaped or (b) they are
part of a balanced pair of unescaped parentheses. (Implementations may impose limits on parentheses
nesting to avoid performance issues, but at least three levels of nesting should be supported.)"

So a reader that follows CommonMark reads `[a](a(b(c(d))).rs)` as one link to `a(b(c(d))).rs`, and
may stop at a deeper nesting. It reads `[a](a(b)` as text. A file named `a(b` needs a backslash
before the parenthesis or angle brackets around the target. pulldown-cmark 0.13.4, the version this repository's lock file holds,
sets its limit at 32 levels, per the constant `LINK_MAX_NESTED_PARENS` of its file
`path@elsewhere@pulldown-cmark/src/parse.rs`.
