---
kind: defect
---
# `transcript show`'s header says "files read" and counts only the shown session's files

## Summary

Every verb of `transcript` prints a header that opens "# files read: <n>". `show` reads every
top-level file of the project to resolve the handle, then reads the session's own file again, and
prints the header of that second read: its count is the shown session's files, not the files read.
A session took the line as evidence that `show` reads one file, and a premise put to the owner was
false.

## Details

### What

- `show` in `path@transcript@src/command.rs` calls `Corpus::read` over every file
  `project_files` returns, resolves the handle, then calls `Corpus::read` again over the session's
  file alone, and its subagent files under `--subagents`, and prints `header(&corpus.inventory, ..)`
  of that second read. A refusal of the handle prints the header of the first read. The comment in
  `show` states the intent: "the header of a session shown counts only the session's own file, and
  its subagent files under `--subagents`, beside the files left out of the project".
- The line is written by `Inventory::header_lines` in `path@transcript@src/inventory.rs`:
  "# files read: {}; harness versions: {}", for every verb.
- Measured on the owner's machine on 2026-12-07, in this repository's main checkout:
  `cargo klarch transcript show c2ac49ef` prints "# files read: 1; harness versions: 2.1.316";
  `cargo klarch transcript show nosuchhandle`, a refusal, prints "# files read: 68" first.
- The instance: C1 of the retrospective workflow file
  2026-11-30-knowledge-architect-transcript-redact-klarch-workflow. The session told the owner that a
  defect of the header did not reach `show`, since "`show` reads one file"; a code-claims reviewer
  found the premise false, and the owner ruled again.
- Ruled out: a wrong count. The count is the one the comment intends; the label names it wrongly.
  For `list` and `search`, which print the header of their one read, "files read" is true.

### Why it matters

A reader of the header, a session or a reviewer, takes the line as a statement of what the command
read, and a claim built on it is false, as the instance shows. The header of `show` is a printed
form the installed text reads, per `design@transcript@transcript-query-verbs` and
`design@knowledge-architect@printed-output-internal-unless-named`, so a new label owes a changelog
entry of the `transcript` crate.

### What would close it

The header of a shown session names its count for what it covers, such as "# files of the
session: 1", or prints both counts, the choice made in the fix; with a test through the binary over
a transcript directory of two sessions in two files, in which `show` of one prints its new label
with the count 1, and `list` still prints "# files read: 2".
