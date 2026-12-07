---
kind: todo
---
# `history reword` names no message or file that cites a subject it rewrites

## Summary

A commit of a branch is cited by its subject, never by its SHA. When `cargo klarch history reword`
changes a commit's subject, every later message of the branch and every document that cites the
commit by its old subject goes stale, and nothing says so: sessions search the log and the tree by
hand. The reword holds both subjects and reads the range, so its plan could name each citation.

## Details

### What

- The rule: this repository's root `CLAUDE.md`, `## Git` point 5, names a branch's commit by its
  subject, per `design@knowledge-architect@no-branch-sha-is-cited`; the installed primer counts a
  commit named by its subject among the text outside the checker's syntax.
- What the command does: the plan of `history reword`, written by `path@history@src/reword.rs`,
  prints each commit it rewrites with its old subject and its new one, and reads no other message
  of the range, and no file, for a quotation of either.
- The instances, from this repository's retrospective workflow files:
  - the branch that fixed four small issues, 2026-12-06, C2: a reword changed a commit's subject;
    two later messages of the branch cited it by its old subject; the session found them by `grep`
    over `git log --format=%B`;
  - the session on the dev profile and CI, 2026-12-02, C6: twice a quoted subject went stale when a
    later history edit changed the subject, in a rejected entry, a spec's table of names and an
    issue's instance; reviewers found each by `git log --grep --fixed-strings`. The file calls those
    edits folds, which this repository now carries by `history squash-scattered --fixups`, whose
    `amend!` commit and gather replace a target's subject as the reword does, so the warning
    belongs to both commands.
- The proposal of the first file: the reword's plan warns about each other message in the range
  that quotes a subject it rewrites, the reword being the cheaper home "since it holds both
  subjects". Extended here to the files of HEAD's tree, where the second file's citations were.
- The rival that stays refused: a check by `commits` that a quoted subject names a commit, which
  `rejected@agent-skills@checked-commit-form-by-subject` records as lost on the cost of reading the
  history on every run and on citations outside the judged range, and which
  `principle@no-history-beyond-the-branch` bounds. The reword's warning runs once, at the edit that
  makes the citation stale, over the range and the subjects the command already reads.
- Constraints on the shape: a subject of several lines, which `git log --format=%s` joins, per
  `issue@check@a-message-with-no-blank-line-after-its-subject-passes`; git asked through the
  library, per `design@knowledge-architect@checker-asks-git-through-the-crate`, a failure of git an
  error, per `principle@failed-git-or-cargo-is-an-error`; what the plan names beside it,
  `issue@history@the-dropped-options-of-reword-wait-for-triage`.

### Why it matters

A stale citation by subject names a commit that no longer exists under that subject, and a reader
of the message or the document cannot find it, against `goal@branch-work-shaped-for-review`. The
search after each reword follows from the range and the two subjects with no judgement, a task
`goal@tasks-a-tool-does-better-are-the-tool-s` gives a tool once knowledge-architect's owner takes
it in, which the owner did at the intake of seventy-nine files.

### What would close it

The plan of `history reword`, and that of `history squash-scattered` where a fold or a gather
replaces a subject, with and without `--apply`, names each message of the range and each
file of HEAD's tree that quotes a subject it rewrites, with a test through the binary for each command over a branch
whose later message quotes a replaced subject; its printed line designed under
`skill@knowledge-architect-design`.
