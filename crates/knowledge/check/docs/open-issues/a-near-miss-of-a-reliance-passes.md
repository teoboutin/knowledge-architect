---
kind: opportunity
---
# A line that almost declares a reliance declares nothing, and `check` passes it

A bullet with `relies-on` and a citation declares that an argument rests on another. If the marker is written another way, the citation still counts
as an ordinary reference. The reader of the premise no longer finds the use under Declared applications, the explanation below the
bullet is lost, and so are the warnings that travel with a declared premise. `design@check@retired-and-malformed-reliances-are-reported` asks us to report a malformed bullet.

We tried the forms on 25 December 2026, each with a design citation after the marker.

| Form | Today |
| --- | --- |
| `relies-on` without backticks, a colon after the closing backtick, or text after the citation | Reported |
| `relies-on:` without backticks | Passes as an ordinary reference. The migration notes of 0.13 tell adopters so. |
| A numbered list, `Relies-on`, `relies_on`, the marker in bold or italic, a colon inside the backticks, a checkbox before it | Passes as an ordinary reference |
| Marker and citation in one pair of backticks | Passes, and `show` finds no reference at all |
| An explanation indented by one space or by a tab | The reliance counts, and the explanation is dropped |
| A heading that ends in `Principle:x` or `Tag:warning` | Passes as an ordinary heading |

None of these stands in our record or in one other project, which have 434 exact declarations between them, so nobody has been misled yet as far as we know.

## Leads

- Report an item of a subject register when only a misspelled marker stands before its first citation. A trial of about 40 lines in
  `path@model@src/reliance/direct.rs` reported the forms in the third and fourth rows, and our record and the tests of model and check still passed.
- Leave alone plain English such as "Relies on the parser", sentences that mention the marker, tables and quotations.
- An adopter who kept a line such as `- relies-on: ...` would get a new finding, so the changelog has to say so.
- In a numbered list, ask for the citation right after the marker. Otherwise a sentence that explains the marker is reported.
- The finding is one of structure, so `show` would refuse the whole record until the line is repaired.
