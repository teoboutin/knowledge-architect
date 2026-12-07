---
kind: design
---
# `transcript.rs`, the tests of `klarch transcript`, is past one read

## Summary

`path@testing@tests/transcript.rs` holds the tests that run `klarch transcript` over the fixtures
of `path@testing@tests/transcripts/`. It is larger than a session can read whole in one pass. The
size signal for a split of `design@agent-skills@module-split-guidelines` holds, and so do two
signals against it. It is weighed again at the design or the planning of the next work that
changes the file's code, per `design@agent-skills@split-issue-reenters-at-planning`.

## Details

### What

- **Size.** On 2026-12-07, a code-shape reviewer read the whole file at the head of the branch
  "transcript-classes-and-take-warnings", which held 1653 lines. The read was refused with "File
  content (30852 tokens) exceeds maximum allowed tokens (25000)". Before that branch, the file held
  1618 lines and 69245 bytes, measured with `git show <commit>:crates/testing/tests/transcript.rs |
  wc -lc` at the main branch's commit "[agent-skills, model, query, worktree-pool, history,
  knowledge-architect] Repairs of the transcript review before the merge of the intake of
  seventy-nine files". The file held 39 tests, counted with
  `grep -c '#\[test\]' crates/testing/tests/transcript.rs` on the same branch.
- **A possible cut.** One test file per verb (`list`, `search`, `show`). The file's own helpers,
  `in_transcripts`, `transcript_config`, `transcript_line`, `to_session` and `show_to`, would move
  beside `transcript`, which `path@testing@tests/transcript_fixtures/mod.rs` already shares with
  `path@testing@tests/transcript_redact.rs`.
- **The signals against.**
  - The file holds the tests of one command and is read against one reference, the design heads of
    `register@transcript@design`.
  - Some tests run more than one verb. `transcript_the_values_classed_are_named_in_no_header` runs
    `list` and `show`, so under a split by verb a review would read across two files whichever file
    held it.
- **The instance.** The branch that classed five values of the transcripts' format added fixtures
  and edited one test of the file, and made no split, because a split was not that work's.

### Why it matters

A review of a change to these tests reads in parts a file it cannot read whole.
`design@agent-skills@module-split-guidelines` names this as the failure a split prevents.

### What would close it

One of these:
- a split of the file, planned and committed before a piece of work that changes its code, as
  `skill@knowledge-architect-planning@cutting-steps-and-slices` says of a split;
- that work's argued decision that no split pays.

### Suspected mechanism

Each work that adds a test of `transcript` appends it to the one file.

### Re-entry point

The design discussion or the planning of the next work that changes the code of
`path@testing@tests/transcript.rs`.
