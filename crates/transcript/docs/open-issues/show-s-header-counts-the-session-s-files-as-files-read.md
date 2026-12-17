---
kind: defect
---
# `transcript show`'s header says "files read" and counts only the shown session's files

## Summary

Every verb of `transcript` prints a header that opens "# files read: <n>". `show` reads every
top-level file whose first chain line has a `cwd` in the project to resolve the handle, then
computes the displayed inventory for the selected file under
`design@transcript@session-snapshot`: its count is the shown
session's files, not the files read.
A session took the line as evidence that `show` reads one file, and a premise put to the owner was
false.

## Details

### What

- At the original observation, `show` in `path@transcript@src/command.rs` called `Corpus::read` over every file
  `project_files` returned, resolved the handle, then called `Corpus::read` again over the session's
  file alone, and its subagent files under `--subagents`, and printed `header(&corpus.inventory, ..)`
  of that second read. A refusal of the handle printed the header of the first read. The comment in
  `show` stated the intent: "the header of a session shown counts only the session's own file, and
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
read, and a claim built on it is false, as the instance shows. The header of `show` is a form the
installed text reads, and it is internal, as `design@transcript@transcript-query-verbs` and
`design@knowledge-architect@printed-output-internal-unless-named` say, so a new label changes no
named form. A new label changes what a session concludes from the header, so it takes a changelog
entry of the `cli` crate, the crate a consumer meets `klarch transcript` through, per
`design@knowledge-architect@entry-owning-component`, as the printed-output head owes for a change
of an internal form that changes what agents do.

A fix built as bounded work of `skill@knowledge-architect-design`, which printed "# files of the
session: <n>" and, under `--json`, `"header": "session-files"`, was dropped at its review before
the merge, on the ground that no stated contract admitted a new label, `path@cli@README.md` then
calling the header stable. The README calls the output of `transcript` internal. That review found
two more facts a fix must weigh, each reproduced over the fixture `gaps` of
`path@testing@tests/transcripts/`:

- the header of a shown session holds lines about files that are not the session's: `show` passes
  every file of the project whose first chain line has no `cwd` to `note_no_cwd` after its second
  read, so `show 9a9a9a9a#2` prints "# unrecognised first chain line "no cwd": 1, first at
  -proj/7b7b7b7b-0000-0000-0000-000000000022.jsonl:2" under a count of 1; under `--redact`, the
  header also holds the notes of the redaction. A label that names the count for the session's
  files alone reads as the scope of those lines too;
- no test reads the label of the header of `search`: in that review, changing its argument to the
  session's label survived every test of `knowledge-architect-testing`,
  `knowledge-architect-transcript`, `knowledge-architect` and `xtask`.

### What would close it

The header of a shown session names its count for what it covers, such as "# files of the
session: 1", or prints both counts, the choice made in the fix; with a test through the binary over
a transcript directory of two sessions in two files, in which `show` of one prints its new label
with the count 1, and `list` and `search` still print "# files read: 2"; with the changelog entry
of `cli`; and with the scope of the lines about files the session does not hold stated, whatever
the label.
