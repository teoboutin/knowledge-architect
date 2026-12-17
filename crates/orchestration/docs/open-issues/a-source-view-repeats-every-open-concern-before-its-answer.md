---
kind: design
---
# A subject or source view of `inspect` prints every open concern before what was asked

## Summary

`inspect ID --source DIGEST` and `inspect ID --subject SUBJECT` open with the whole list of open
concerns. With 32 open, the requested text began on the second page of both views.

## Details

### What

`inspect` in `path@orchestration@src/inspect.rs` pushes one unit per open concern before it reads the
`subject` and `source` arguments. Observed on 2026-12-17 over a Work with 32 open concerns: the first
page of each view ended at unit 35 of 37 and held the concerns and three check lines alone. The
requested source was unit 36. Read in the order the tool suggests, the overview, a source and a
subject, the same 32 concerns are delivered three times.

Suspected mechanism: `design@orchestration@search-demands` has a reader see open obligations even
when only a subject summary is asked for, and the code applies that to a source view too and prints
the concerns whole, where the summary line of each view already counts them.

### Why it matters

The reader spends most of a page on text it has already read and must follow a cursor to reach what
it named. A reader who stops at the first page sees none of it.

### What would close it

A decision, against `design@orchestration@search-demands`, on what a view with a chosen subject or
source owes about open concerns: the count alone, the concerns after the answer, or those of the
subject. It also weighs `design@orchestration@grounding-recovery`, which inspects concerns independently
of presentation, `design@orchestration@answering-light-demands`, which relies on open items surviving
a view, and the help of `--subject`, which promises the open concerns. Then a test over a Work with
more concerns than one page holds.
