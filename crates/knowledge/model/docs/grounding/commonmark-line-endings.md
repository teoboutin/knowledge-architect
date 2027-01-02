# CommonMark's line endings

Read in the CommonMark specification, version 0.31.2, at <https://spec.commonmark.org/0.31.2/>,
section 2.1, "Characters and lines". It grounds the refusal of a line break in a value the preamble
of a changelog writes, `design@model@preamble-values-hold-no-line-break`. It is read again at that
source, or at the version the specification has reached.

## Which bytes separate lines in CommonMark `subject:a-lone-carriage-return-ends-a-commonmark-line`

### What a line ending is

The specification: "A line ending is a line feed (U+000A), a carriage return (U+000D) not followed
by a line feed, or a carriage return and a following line feed."

So a lone carriage return ends a line for a renderer that follows CommonMark, as a line feed does,
while a reader that splits on the line feed alone, as the changelog's readers in
`path@model@src/changelogs/` do, reads no line ending there.
