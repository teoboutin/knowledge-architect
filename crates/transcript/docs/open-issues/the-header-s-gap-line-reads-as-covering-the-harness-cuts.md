---
kind: todo
---
# The header's closing line, which names every line above it a gap of the command, follows the harness's cuts too

## Summary

The header that `cargo klarch transcript list` prints ends with the line "each unrecognised value,
unlabelled line and line that is no JSON above is a gap of this command: report it as a finding on
the checker in the retrospective". When the header holds only lines that name a cut by the harness,
that closing line still follows them, so a reader can take a cut for a gap of the command and report
it.

## Details

### What

Seen in the transcript review of the branch agent-text-change-shape: `cargo klarch transcript list
--containing ...` printed, for sessions other than the reviewed one, lines naming cuts by the
harness, then the closing line. No line above it named an unrecognised value, an unlabelled line or
a line that is no JSON. The closing line names its kinds, and a cut is none of them, but it sits
under the cuts with nothing between. The reviewer named it as a line a reader can misread; no reader
has yet reported a cut as a gap. The line's text is asserted by `path@testing@tests/transcript.rs`
and `path@testing@tests/transcript_redact.rs`.

### Why it matters

A cut reported as a gap of the command sends a retrospective finding on the checker for what is the
harness's behaviour, which the intake must then rule out. The header exists so that a reader acts on
each line by its kind. The entry strains no recorded decision.

### What would close it

The closing line printed only when the header holds a line of a kind it names, placed right under
those lines, with a test over a header of cuts alone that finds no such line; or the closing line
reworded to say that a cut by the harness is no gap.
