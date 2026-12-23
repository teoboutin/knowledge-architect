---
kind: defect
---
# Reading a session still being written reports its unfinished end as a defect

Transcript reviewers often read a session that is still running. `transcript
show` then calls two normal states gaps of the reader and asks for a report.

- **Codex.** The call doing the reading has no result yet. The header says
  `unrecognised Codex "call without recorded result"`.
- **Both harnesses.** A last line still being written is reported as `not JSON`.
  Reproduced on Claude Code files and read in the code for Codex.

Expected: the header says that the session was still being written.

## Leads

A reader of ours for running workers told the cases apart. It left an
unterminated last line pending and reported it only once the writer had
stopped. A last line without a newline can still be complete JSON. See
`git show 3073f9161:crates/transcript/src/live.rs`. A call without a result
elsewhere in the file still deserves a report.
